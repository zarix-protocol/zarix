//! Unstake LP Tokens Handler

use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program::invoke_signed,
    program_error::ProgramError,
    program_pack::Pack,
    pubkey::Pubkey,
};

use crate::constants::*;
use crate::log_msg;
use crate::state::*;
use crate::utils::*;

/// Unstake LP tokens after lock period expires
#[inline(never)]
pub fn unstake_lp(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    stake_index: u64,
) -> ProgramResult {
    log_msg!("Instruction: UnstakeLP for stake #{}", stake_index);

    let accounts_iter = &mut accounts.iter();
    let user = next_account_info(accounts_iter)?;
    let lp_staker_info = next_account_info(accounts_iter)?;
    let lp_stake_pda_info = next_account_info(accounts_iter)?;
    let lp_gauge_info = next_account_info(accounts_iter)?;
    let user_lp_token_account = next_account_info(accounts_iter)?;
    let gauge_lp_vault = next_account_info(accounts_iter)?;
    let lp_vault_authority_info = next_account_info(accounts_iter)?;
    let program_state_info = next_account_info(accounts_iter)?;
    let token_program = next_account_info(accounts_iter)?;
    let clock_info = next_account_info(accounts_iter)?;

    require_signer(user)?;
    require_clock_sysvar(clock_info)?;
    require_token_program(token_program)?;
    require_program_owner(program_state_info, program_id, "Program state")?;
    require_program_owner(lp_gauge_info, program_id, "LP Gauge")?;
    require_program_owner(lp_staker_info, program_id, "LP Staker")?;
    require_program_owner(lp_stake_pda_info, program_id, "LP Stake PDA")?;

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

    let (staker_pda, _) = Pubkey::find_program_address(
        &[b"lp_staker", lp_gauge_info.key.as_ref(), user.key.as_ref()],
        program_id,
    );
    if staker_pda != *lp_staker_info.key {
        solana_program::msg!("Invalid LP staker PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    let staker_data = lp_staker_info.data.borrow();
    let mut lp_staker = LPStakerAccount::try_from_slice(&staker_data)
        .map_err(|_| ProgramError::InvalidAccountData)?;
    drop(staker_data);

    if lp_staker.discriminator != LP_STAKER_DISCRIMINATOR {
        solana_program::msg!("Invalid LP staker discriminator");
        return Err(ProgramError::InvalidAccountData);
    }

    if lp_staker.owner != *user.key {
        solana_program::msg!("LP staker account owner mismatch");
        return Err(ProgramError::InvalidAccountData);
    }

    let stake_index_bytes = stake_index.to_le_bytes();
    let (stake_pda, _) = Pubkey::find_program_address(
        &[
            b"lp_stake",
            lp_gauge_info.key.as_ref(),
            user.key.as_ref(),
            &stake_index_bytes,
        ],
        program_id,
    );
    if stake_pda != *lp_stake_pda_info.key {
        solana_program::msg!("Invalid LP stake PDA for index {}", stake_index);
        return Err(ProgramError::InvalidAccountData);
    }

    let stake_data = lp_stake_pda_info.data.borrow();
    let lp_stake = if stake_data.len() >= LPStakePDA::SERIALIZED_SIZE {
        LPStakePDA::try_from_slice(&stake_data[..LPStakePDA::SERIALIZED_SIZE])
            .map_err(|_| ProgramError::InvalidAccountData)?
    } else {
        solana_program::msg!(
            "LP Stake data too short: {} < {}",
            stake_data.len(),
            LPStakePDA::SERIALIZED_SIZE
        );
        return Err(ProgramError::InvalidAccountData);
    };
    drop(stake_data);

    if lp_stake.discriminator != LP_STAKE_PDA_DISCRIMINATOR {
        solana_program::msg!("Invalid LP stake PDA discriminator");
        return Err(ProgramError::InvalidAccountData);
    }

    if lp_stake.owner != *user.key {
        solana_program::msg!("LP stake owner mismatch");
        return Err(ProgramError::InvalidAccountData);
    }

    if lp_stake.is_closed {
        solana_program::msg!("LP stake is already closed");
        return Err(ProgramError::InvalidAccountData);
    }

    if lp_stake.lp_amount == 0 {
        solana_program::msg!("No LP tokens in this stake");
        return Err(ProgramError::InvalidAccountData);
    }

    let clock_data = clock_info.data.borrow();
    let clock = deserialize_clock(&clock_data)?;

    if clock.unix_timestamp < lp_stake.lock_end_timestamp {
        let remaining = lp_stake.lock_end_timestamp - clock.unix_timestamp;
        let remaining_days = remaining / DEFAULT_SECONDS_PER_DAY;
        solana_program::msg!(
            "LP lock period not complete. {} days remaining.",
            remaining_days
        );
        return Err(ProgramError::Custom(120));
    }

    let amount_to_return = lp_stake.lp_amount;

    let (gauge_vault_pda, gauge_vault_bump) =
        Pubkey::find_program_address(&[b"lp_vault", lp_gauge_info.key.as_ref()], program_id);

    let vault_data = gauge_lp_vault.try_borrow_data()?;
    if vault_data.len() < spl_token::state::Account::LEN {
        solana_program::msg!("LP vault is not a valid token account");
        return Err(ProgramError::InvalidAccountData);
    }
    let vault_account = spl_token::state::Account::unpack(&vault_data)?;
    drop(vault_data);

    if vault_account.owner != gauge_vault_pda {
        solana_program::msg!("LP vault owner mismatch");
        return Err(ProgramError::InvalidAccountData);
    }

    if *lp_vault_authority_info.key != gauge_vault_pda {
        solana_program::msg!("Invalid LP vault authority PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    let _ = validate_token_account(
        user_lp_token_account,
        user.key,
        &gauge_state.pool_mint,
        "User LP",
    )?;

    invoke_signed(
        &spl_token::instruction::transfer(
            token_program.key,
            gauge_lp_vault.key,
            user_lp_token_account.key,
            &gauge_vault_pda,
            &[],
            amount_to_return,
        )?,
        &[
            gauge_lp_vault.clone(),
            user_lp_token_account.clone(),
            lp_vault_authority_info.clone(),
            token_program.clone(),
        ],
        &[&[b"lp_vault", lp_gauge_info.key.as_ref(), &[gauge_vault_bump]]],
    )?;

    let weighted_lp = (lp_stake.lp_amount as u128)
        .checked_mul(lp_stake.lock_multiplier as u128)
        .and_then(|v| v.checked_div(1000))
        .ok_or(ProgramError::InvalidAccountData)?;
    gauge_state.total_lp_staked = gauge_state.total_lp_staked.saturating_sub(amount_to_return);
    gauge_state.total_weighted_lp = gauge_state.total_weighted_lp.saturating_sub(weighted_lp);
    gauge_state.serialize(&mut &mut lp_gauge_info.data.borrow_mut()[..])?;

    state.global_total_weighted_lp = state.global_total_weighted_lp.saturating_sub(weighted_lp);
    state.serialize(&mut &mut program_state_info.data.borrow_mut()[..])?;

    lp_staker.active_stake_count = lp_staker.active_stake_count.saturating_sub(1);
    lp_staker.total_lp_staked = lp_staker.total_lp_staked.saturating_sub(amount_to_return);
    lp_staker.serialize(&mut &mut lp_staker_info.data.borrow_mut()[..])?;

    // Close stake PDA and refund rent
    let stake_lamports = lp_stake_pda_info.lamports();
    **lp_stake_pda_info.try_borrow_mut_lamports()? = 0;
    **user.try_borrow_mut_lamports()? = user
        .lamports()
        .checked_add(stake_lamports)
        .ok_or(ProgramError::InvalidAccountData)?;

    let mut stake_data = lp_stake_pda_info.try_borrow_mut_data()?;
    stake_data.fill(0);

    log_msg!(
        "Unstaked LP stake #{}: {} LP tokens, returned {} lamports rent",
        stake_index,
        amount_to_return,
        stake_lamports
    );

    Ok(())
}
