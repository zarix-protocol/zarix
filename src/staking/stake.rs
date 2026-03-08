//! Stake Tokens Handler

use borsh::BorshSerialize;
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program::invoke,
    program::invoke_signed,
    program_error::ProgramError,
    pubkey::Pubkey,
    sysvar::{rent::Rent, SysvarSerialize},
};
use solana_system_interface::instruction as system_instruction;

use crate::constants::*;
use crate::log_msg;
use crate::state::*;
use crate::utils::*;

/// Stake ZARIX tokens with specified lock duration
#[inline(never)]
pub fn stake(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    amount: u64,
    lock_duration_days: u64,
) -> ProgramResult {
    log_msg!(
        "Instruction: Stake {} ZARIX with {}-day lock",
        amount,
        lock_duration_days
    );

    if !(MIN_LOCK_DURATION_DAYS..=MAX_LOCK_DURATION_DAYS).contains(&lock_duration_days) {
        solana_program::msg!(
            "Lock duration must be between {} and {} days",
            MIN_LOCK_DURATION_DAYS,
            MAX_LOCK_DURATION_DAYS
        );
        return Err(ProgramError::Custom(142));
    }

    let accounts_iter = &mut accounts.iter();
    let user = next_account_info(accounts_iter)?;
    let user_account_info = next_account_info(accounts_iter)?;
    let stake_pda_info = next_account_info(accounts_iter)?;
    let user_token_account = next_account_info(accounts_iter)?;
    let program_vault = next_account_info(accounts_iter)?;
    let program_state_info = next_account_info(accounts_iter)?;
    let token_program = next_account_info(accounts_iter)?;
    let clock_info = next_account_info(accounts_iter)?;
    let system_program = next_account_info(accounts_iter)?;
    let rent_info = next_account_info(accounts_iter)?;

    require_signer(user)?;
    require_clock_sysvar(clock_info)?;
    require_token_program(token_program)?;
    require_system_program(system_program)?;
    require_program_owner(program_state_info, program_id, "Program state")?;

    let (expected_user_pda, user_bump) =
        Pubkey::find_program_address(&[b"user", user.key.as_ref()], program_id);
    if expected_user_pda != *user_account_info.key {
        solana_program::msg!("Invalid user account PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    let mut state = load_program_state_checked(program_state_info, program_id)?;
    if state.is_paused {
        solana_program::msg!("Program is paused");
        return Err(ProgramError::Custom(100));
    }

    if state.staker_reward_pool_balance <= MINIMUM_POOL_FOR_GOVERNANCE {
        solana_program::msg!("Staker reward pool at governance reserve - new stakes paused");
        return Err(ProgramError::Custom(126));
    }

    let (vault_pda, _) = Pubkey::find_program_address(&[b"vault"], program_id);
    if program_vault.owner != &spl_token::id() {
        solana_program::msg!("Vault is not a token account");
        return Err(ProgramError::InvalidAccountData);
    }

    let _ = validate_token_account(program_vault, &vault_pda, &state.token_mint, "Vault")?;
    let _ = validate_token_account(user_token_account, user.key, &state.token_mint, "User")?;

    if amount < state.min_stake_amount {
        solana_program::msg!(
            "Amount below minimum stake: {} < {}",
            amount,
            state.min_stake_amount
        );
        return Err(ProgramError::InvalidArgument);
    }

    let clock_data = clock_info.data.borrow();
    let clock = deserialize_clock(&clock_data)?;

    let rent = Rent::from_account_info(rent_info)?;
    let user_space = std::mem::size_of::<UserAccount>();
    let user_lamports_needed = rent.minimum_balance(user_space);

    if user_account_info.data_len() == 0
        && user_account_info.lamports() > 0
        && user_account_info.lamports() < user_lamports_needed
    {
        let top_up = user_lamports_needed - user_account_info.lamports();
        invoke(
            &system_instruction::transfer(user.key, user_account_info.key, top_up),
            &[
                user.clone(),
                user_account_info.clone(),
                system_program.clone(),
            ],
        )?;
    }

    let mut user_account = if user_account_info.data_len() > 0 && user_account_info.lamports() > 0 {
        load_user_account(user_account_info)?
    } else if user_account_info.lamports() >= user_lamports_needed
        && user_account_info.data_len() == 0
    {
        log_msg!("UserAccount pre-funded, allocating space");

        invoke_signed(
            &system_instruction::allocate(user_account_info.key, user_space as u64),
            &[user_account_info.clone()],
            &[&[b"user", user.key.as_ref(), &[user_bump]]],
        )?;

        invoke_signed(
            &system_instruction::assign(user_account_info.key, program_id),
            &[user_account_info.clone()],
            &[&[b"user", user.key.as_ref(), &[user_bump]]],
        )?;

        UserAccount {
            discriminator: USER_ACCOUNT_DISCRIMINATOR,
            owner: *user.key,
            is_activated: true,
            next_stake_index: 0,
            active_stake_count: 0,
            total_earned_rewards: 0,
            voting_power: 0,
            first_stake_timestamp: clock.unix_timestamp,
            last_voted_standard_proposal: 0,
            last_voted_critical_proposal: 0,
            last_voted_upgrade_proposal: 0,
            total_staked_amount: 0,
            voting_power_snapshot: 0,
            snapshot_set_at: 0,
            _reserved: [0u8; 48],
        }
    } else {
        invoke_signed(
            &system_instruction::create_account(
                user.key,
                user_account_info.key,
                user_lamports_needed,
                user_space as u64,
                program_id,
            ),
            &[
                user.clone(),
                user_account_info.clone(),
                system_program.clone(),
            ],
            &[&[b"user", user.key.as_ref(), &[user_bump]]],
        )?;

        UserAccount {
            discriminator: USER_ACCOUNT_DISCRIMINATOR,
            owner: *user.key,
            is_activated: true,
            next_stake_index: 0,
            active_stake_count: 0,
            total_earned_rewards: 0,
            voting_power: 0,
            first_stake_timestamp: clock.unix_timestamp,
            last_voted_standard_proposal: 0,
            last_voted_critical_proposal: 0,
            last_voted_upgrade_proposal: 0,
            total_staked_amount: 0,
            voting_power_snapshot: 0,
            snapshot_set_at: 0,
            _reserved: [0u8; 48],
        }
    };

    if user_account.owner != *user.key {
        solana_program::msg!("User account owner mismatch");
        return Err(ProgramError::InvalidAccountData);
    }

    if user_account.active_stake_count == 0 && user_account.next_stake_index > 0 {
        user_account.first_stake_timestamp = clock.unix_timestamp;
    }

    // Enforce aggregate max stake per user (prevents bypass via multiple stakes)
    let new_total_staked = user_account
        .total_staked_amount
        .checked_add(amount)
        .ok_or(ProgramError::InvalidAccountData)?;
    if new_total_staked > MAX_STAKE_AMOUNT_PER_USER {
        solana_program::msg!(
            "Total stake would exceed max per user: {} + {} > {}",
            user_account.total_staked_amount,
            amount,
            MAX_STAKE_AMOUNT_PER_USER
        );
        return Err(ProgramError::Custom(123));
    }

    let stake_index = user_account.next_stake_index;

    let (expected_stake_pda, stake_bump) = derive_stake_pda(user.key, stake_index, program_id);
    if expected_stake_pda != *stake_pda_info.key {
        solana_program::msg!("Invalid stake PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    let stake_space = std::mem::size_of::<StakePDA>();
    let stake_lamports = rent.minimum_balance(stake_space);

    if stake_pda_info.data_len() == 0
        && stake_pda_info.lamports() > 0
        && stake_pda_info.lamports() < stake_lamports
    {
        let top_up = stake_lamports - stake_pda_info.lamports();
        invoke(
            &system_instruction::transfer(user.key, stake_pda_info.key, top_up),
            &[user.clone(), stake_pda_info.clone(), system_program.clone()],
        )?;
    }

    if stake_pda_info.lamports() >= stake_lamports && stake_pda_info.data_len() == 0 {
        log_msg!("StakePDA pre-funded, allocating space");

        invoke_signed(
            &system_instruction::allocate(stake_pda_info.key, stake_space as u64),
            &[stake_pda_info.clone()],
            &[&[
                b"stake",
                user.key.as_ref(),
                &stake_index.to_le_bytes(),
                &[stake_bump],
            ]],
        )?;

        invoke_signed(
            &system_instruction::assign(stake_pda_info.key, program_id),
            &[stake_pda_info.clone()],
            &[&[
                b"stake",
                user.key.as_ref(),
                &stake_index.to_le_bytes(),
                &[stake_bump],
            ]],
        )?;
    } else {
        invoke_signed(
            &system_instruction::create_account(
                user.key,
                stake_pda_info.key,
                stake_lamports,
                stake_space as u64,
                program_id,
            ),
            &[user.clone(), stake_pda_info.clone(), system_program.clone()],
            &[&[
                b"stake",
                user.key.as_ref(),
                &stake_index.to_le_bytes(),
                &[stake_bump],
            ]],
        )?;
    }

    // Transfer tokens to vault
    invoke(
        &spl_token::instruction::transfer(
            token_program.key,
            user_token_account.key,
            program_vault.key,
            user.key,
            &[],
            amount,
        )?,
        &[
            user_token_account.clone(),
            program_vault.clone(),
            user.clone(),
            token_program.clone(),
        ],
    )?;

    let lock_end_timestamp =
        clock.unix_timestamp + (lock_duration_days as i64 * DEFAULT_SECONDS_PER_DAY);
    let voting_multiplier = calculate_voting_multiplier_from_state(lock_duration_days, &state);

    process_epoch_transition_if_needed(&mut state, clock.unix_timestamp);

    let current_epoch = calculate_current_epoch(clock.unix_timestamp, state.genesis_timestamp);
    let activation_epoch = current_epoch + 1;

    let stake_pda = StakePDA {
        discriminator: STAKE_PDA_DISCRIMINATOR,
        owner: *user.key,
        stake_index,
        amount,
        start_timestamp: clock.unix_timestamp,
        lock_duration_days,
        lock_end_timestamp,
        last_claim_timestamp: clock.unix_timestamp,
        total_withdrawn: 0,
        voting_power_multiplier: voting_multiplier,
        last_partial_unstake_timestamp: 0,
        is_closed: false,
        is_pending: true,
        activation_epoch,
        accumulated_rewards: 0,
        _reserved: [0u8; 64],
        last_reward_epoch: activation_epoch.saturating_sub(1),
        total_claimed_rewards: 0,
    };
    stake_pda.serialize(&mut &mut stake_pda_info.data.borrow_mut()[..])?;

    if user_account.snapshot_set_at == 0 {
        user_account.voting_power_snapshot = user_account.voting_power;
    }
    user_account.snapshot_set_at = clock.unix_timestamp;

    user_account.next_stake_index = stake_index
        .checked_add(1)
        .ok_or(ProgramError::InvalidAccountData)?;
    user_account.active_stake_count = user_account
        .active_stake_count
        .checked_add(1)
        .ok_or(ProgramError::InvalidAccountData)?;
    user_account.total_staked_amount = user_account
        .total_staked_amount
        .checked_add(amount)
        .ok_or(ProgramError::InvalidAccountData)?;

    user_account.serialize(&mut &mut user_account_info.data.borrow_mut()[..])?;

    state.pending_network_stake = state
        .pending_network_stake
        .checked_add(amount)
        .ok_or(ProgramError::InvalidAccountData)?;
    state.serialize(&mut &mut program_state_info.data.borrow_mut()[..])?;

    log_msg!(
        "Staked {} ZARIX with {}-day lock (index: {}, activation epoch: {})",
        amount,
        lock_duration_days,
        stake_index,
        activation_epoch
    );

    Ok(())
}
