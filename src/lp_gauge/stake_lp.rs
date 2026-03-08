//! Stake LP Tokens Handler

use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program::invoke,
    program::invoke_signed,
    program_error::ProgramError,
    program_pack::Pack,
    pubkey::Pubkey,
    sysvar::{rent::Rent, SysvarSerialize},
};
use solana_system_interface::instruction as system_instruction;

use crate::constants::*;
use crate::log_msg;
use crate::state::*;
use crate::utils::*;

/// Stake LP tokens with optional lock duration
#[inline(never)]
pub fn stake_lp(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    amount: u64,
    lock_duration_days: u64,
) -> ProgramResult {
    log_msg!(
        "Instruction: StakeLP {} with {} day lock",
        amount,
        lock_duration_days
    );

    if lock_duration_days > MAX_LP_LOCK_DURATION_DAYS {
        solana_program::msg!("LP lock duration max is {} days", MAX_LP_LOCK_DURATION_DAYS);
        return Err(ProgramError::InvalidArgument);
    }

    if amount == 0 {
        solana_program::msg!("Amount must be greater than 0");
        return Err(ProgramError::InvalidArgument);
    }

    let accounts_iter = &mut accounts.iter();
    let user = next_account_info(accounts_iter)?;
    let lp_staker_info = next_account_info(accounts_iter)?;
    let lp_stake_pda_info = next_account_info(accounts_iter)?;
    let lp_gauge_info = next_account_info(accounts_iter)?;
    let user_lp_token_account = next_account_info(accounts_iter)?;
    let gauge_lp_vault = next_account_info(accounts_iter)?;
    let program_state_info = next_account_info(accounts_iter)?;
    let token_program = next_account_info(accounts_iter)?;
    let clock_info = next_account_info(accounts_iter)?;
    let system_program = next_account_info(accounts_iter)?;
    let rent_info = next_account_info(accounts_iter)?;

    require_signer(user)?;
    require_clock_sysvar(clock_info)?;
    require_token_program(token_program)?;
    require_program_owner(program_state_info, program_id, "Program state")?;
    require_program_owner(lp_gauge_info, program_id, "LP Gauge")?;

    let mut state = load_program_state_checked(program_state_info, program_id)?;
    if state.is_paused {
        solana_program::msg!("Program is paused");
        return Err(ProgramError::Custom(100));
    }

    let gauge_data = lp_gauge_info.data.borrow();
    let mut gauge_state = if gauge_data.len() >= LPGaugeState::SERIALIZED_SIZE {
        LPGaugeState::try_from_slice(&gauge_data[..LPGaugeState::SERIALIZED_SIZE])
            .map_err(|_| ProgramError::InvalidAccountData)?
    } else {
        solana_program::msg!(
            "LP Gauge data too short: {} < {}",
            gauge_data.len(),
            LPGaugeState::SERIALIZED_SIZE
        );
        return Err(ProgramError::InvalidAccountData);
    };
    drop(gauge_data);

    if gauge_state.discriminator != LP_GAUGE_DISCRIMINATOR {
        solana_program::msg!("Invalid LP gauge discriminator");
        return Err(ProgramError::InvalidAccountData);
    }

    if !gauge_state.is_active {
        solana_program::msg!("LP Gauge is not active");
        return Err(ProgramError::InvalidAccountData);
    }

    let mut is_authorized = false;
    for i in 0..state.authorized_gauge_count as usize {
        if state.authorized_gauges[i] == gauge_state.pool_mint {
            is_authorized = true;
            break;
        }
    }
    if !is_authorized {
        solana_program::msg!("LP gauge has been deactivated by governance");
        return Err(ProgramError::Custom(251));
    }

    let (lp_vault_pda, _) =
        Pubkey::find_program_address(&[b"lp_vault", lp_gauge_info.key.as_ref()], program_id);

    let vault_data = gauge_lp_vault.try_borrow_data()?;
    if vault_data.len() < spl_token::state::Account::LEN {
        solana_program::msg!("LP vault is not a valid token account");
        return Err(ProgramError::InvalidAccountData);
    }
    let vault_account = spl_token::state::Account::unpack(&vault_data)?;
    drop(vault_data);

    if vault_account.owner != lp_vault_pda {
        solana_program::msg!("LP vault owner mismatch");
        return Err(ProgramError::InvalidAccountData);
    }

    if vault_account.mint != gauge_state.pool_mint {
        solana_program::msg!("LP vault mint mismatch");
        return Err(ProgramError::InvalidAccountData);
    }

    let (staker_pda, staker_bump) = Pubkey::find_program_address(
        &[b"lp_staker", lp_gauge_info.key.as_ref(), user.key.as_ref()],
        program_id,
    );
    if staker_pda != *lp_staker_info.key {
        solana_program::msg!("Invalid LP staker PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    let clock_data = clock_info.data.borrow();
    let clock = deserialize_clock(&clock_data)?;

    let rent = Rent::from_account_info(rent_info)?;
    let staker_space = std::mem::size_of::<LPStakerAccount>();
    let staker_lamports_needed = rent.minimum_balance(staker_space);

    if lp_staker_info.data_len() == 0
        && lp_staker_info.lamports() > 0
        && lp_staker_info.lamports() < staker_lamports_needed
    {
        let top_up = staker_lamports_needed - lp_staker_info.lamports();
        invoke(
            &system_instruction::transfer(user.key, lp_staker_info.key, top_up),
            &[user.clone(), lp_staker_info.clone(), system_program.clone()],
        )?;
    }

    let mut lp_staker = if lp_staker_info.data_len() > 0 && lp_staker_info.lamports() > 0 {
        let staker_data = lp_staker_info.data.borrow();
        let staker = LPStakerAccount::try_from_slice(&staker_data)
            .map_err(|_| ProgramError::InvalidAccountData)?;
        if staker.discriminator != LP_STAKER_DISCRIMINATOR {
            solana_program::msg!("Invalid LP staker discriminator");
            return Err(ProgramError::InvalidAccountData);
        }
        staker
    } else if lp_staker_info.lamports() >= staker_lamports_needed && lp_staker_info.data_len() == 0
    {
        log_msg!("LPStakerAccount pre-funded, allocating space");

        invoke_signed(
            &system_instruction::allocate(lp_staker_info.key, staker_space as u64),
            &[lp_staker_info.clone()],
            &[&[
                b"lp_staker",
                lp_gauge_info.key.as_ref(),
                user.key.as_ref(),
                &[staker_bump],
            ]],
        )?;

        invoke_signed(
            &system_instruction::assign(lp_staker_info.key, program_id),
            &[lp_staker_info.clone()],
            &[&[
                b"lp_staker",
                lp_gauge_info.key.as_ref(),
                user.key.as_ref(),
                &[staker_bump],
            ]],
        )?;

        LPStakerAccount {
            discriminator: LP_STAKER_DISCRIMINATOR,
            owner: *user.key,
            gauge: *lp_gauge_info.key,
            next_stake_index: 0,
            active_stake_count: 0,
            total_lp_staked: 0,
            total_earned_rewards: 0,
            _reserved: [0u8; 56],
        }
    } else {
        invoke_signed(
            &system_instruction::create_account(
                user.key,
                lp_staker_info.key,
                staker_lamports_needed,
                staker_space as u64,
                program_id,
            ),
            &[user.clone(), lp_staker_info.clone()],
            &[&[
                b"lp_staker",
                lp_gauge_info.key.as_ref(),
                user.key.as_ref(),
                &[staker_bump],
            ]],
        )?;

        LPStakerAccount {
            discriminator: LP_STAKER_DISCRIMINATOR,
            owner: *user.key,
            gauge: *lp_gauge_info.key,
            next_stake_index: 0,
            active_stake_count: 0,
            total_lp_staked: 0,
            total_earned_rewards: 0,
            _reserved: [0u8; 56],
        }
    };

    let stake_index = lp_staker.next_stake_index;

    let stake_index_bytes = stake_index.to_le_bytes();
    let (stake_pda, stake_bump) = Pubkey::find_program_address(
        &[
            b"lp_stake",
            lp_gauge_info.key.as_ref(),
            user.key.as_ref(),
            &stake_index_bytes,
        ],
        program_id,
    );
    if stake_pda != *lp_stake_pda_info.key {
        solana_program::msg!("Invalid LP stake PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    let stake_space = std::mem::size_of::<LPStakePDA>();
    let stake_lamports = rent.minimum_balance(stake_space);

    if lp_stake_pda_info.data_len() == 0
        && lp_stake_pda_info.lamports() > 0
        && lp_stake_pda_info.lamports() < stake_lamports
    {
        let top_up = stake_lamports - lp_stake_pda_info.lamports();
        invoke(
            &system_instruction::transfer(user.key, lp_stake_pda_info.key, top_up),
            &[
                user.clone(),
                lp_stake_pda_info.clone(),
                system_program.clone(),
            ],
        )?;
    }

    if lp_stake_pda_info.lamports() >= stake_lamports && lp_stake_pda_info.data_len() == 0 {
        log_msg!("LPStakePDA pre-funded, allocating space");

        invoke_signed(
            &system_instruction::allocate(lp_stake_pda_info.key, stake_space as u64),
            &[lp_stake_pda_info.clone()],
            &[&[
                b"lp_stake",
                lp_gauge_info.key.as_ref(),
                user.key.as_ref(),
                &stake_index_bytes,
                &[stake_bump],
            ]],
        )?;

        invoke_signed(
            &system_instruction::assign(lp_stake_pda_info.key, program_id),
            &[lp_stake_pda_info.clone()],
            &[&[
                b"lp_stake",
                lp_gauge_info.key.as_ref(),
                user.key.as_ref(),
                &stake_index_bytes,
                &[stake_bump],
            ]],
        )?;
    } else {
        invoke_signed(
            &system_instruction::create_account(
                user.key,
                lp_stake_pda_info.key,
                stake_lamports,
                stake_space as u64,
                program_id,
            ),
            &[user.clone(), lp_stake_pda_info.clone()],
            &[&[
                b"lp_stake",
                lp_gauge_info.key.as_ref(),
                user.key.as_ref(),
                &stake_index_bytes,
                &[stake_bump],
            ]],
        )?;
    }

    let lock_multiplier = calculate_lp_multiplier_from_state(lock_duration_days, &state);
    let lock_end_timestamp =
        clock.unix_timestamp + (lock_duration_days as i64 * DEFAULT_SECONDS_PER_DAY);

    let lp_stake = LPStakePDA {
        discriminator: LP_STAKE_PDA_DISCRIMINATOR,
        owner: *user.key,
        gauge: *lp_gauge_info.key,
        stake_index,
        lp_amount: amount,
        lock_duration_days,
        lock_end_timestamp,
        lock_multiplier,
        stake_timestamp: clock.unix_timestamp,
        last_claim_timestamp: clock.unix_timestamp,
        total_earned_rewards: 0,
        is_closed: false,
        accumulated_rewards: 0,
        _reserved: [0u8; 47],
    };
    lp_stake.serialize(&mut &mut lp_stake_pda_info.data.borrow_mut()[..])?;

    invoke(
        &spl_token::instruction::transfer(
            token_program.key,
            user_lp_token_account.key,
            gauge_lp_vault.key,
            user.key,
            &[],
            amount,
        )?,
        &[
            user_lp_token_account.clone(),
            gauge_lp_vault.clone(),
            user.clone(),
            token_program.clone(),
        ],
    )?;

    lp_staker.next_stake_index = stake_index
        .checked_add(1)
        .ok_or(ProgramError::InvalidAccountData)?;
    lp_staker.active_stake_count = lp_staker
        .active_stake_count
        .checked_add(1)
        .ok_or(ProgramError::InvalidAccountData)?;
    lp_staker.total_lp_staked = lp_staker
        .total_lp_staked
        .checked_add(amount)
        .ok_or(ProgramError::InvalidAccountData)?;
    lp_staker.serialize(&mut &mut lp_staker_info.data.borrow_mut()[..])?;

    let weighted_lp = (amount as u128)
        .checked_mul(lock_multiplier as u128)
        .and_then(|v| v.checked_div(1000))
        .ok_or(ProgramError::InvalidAccountData)?;

    gauge_state.total_lp_staked = gauge_state
        .total_lp_staked
        .checked_add(amount)
        .ok_or(ProgramError::InvalidAccountData)?;
    gauge_state.total_weighted_lp = gauge_state
        .total_weighted_lp
        .checked_add(weighted_lp)
        .ok_or(ProgramError::InvalidAccountData)?;
    gauge_state.serialize(&mut &mut lp_gauge_info.data.borrow_mut()[..])?;

    state.global_total_weighted_lp = state
        .global_total_weighted_lp
        .checked_add(weighted_lp)
        .ok_or(ProgramError::InvalidAccountData)?;
    state.serialize(&mut &mut program_state_info.data.borrow_mut()[..])?;

    log_msg!(
        "Created LP stake #{}: {} LP, {}x multiplier",
        stake_index,
        amount,
        lock_multiplier as f64 / 1000.0
    );

    Ok(())
}
