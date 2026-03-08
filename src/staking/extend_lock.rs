//! Extend Lock Duration Handler

use borsh::BorshSerialize;
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
};

use crate::constants::*;
use crate::log_msg;
use crate::utils::*;

/// Extend lock duration for existing stake
#[inline(never)]
pub fn extend_lock(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    stake_index: u64,
    new_lock_duration_days: u64,
) -> ProgramResult {
    log_msg!(
        "Instruction: ExtendLock for stake {} to {} days",
        stake_index,
        new_lock_duration_days
    );

    if !(MIN_LOCK_DURATION_DAYS..=MAX_LOCK_DURATION_DAYS).contains(&new_lock_duration_days) {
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
    let program_state_info = next_account_info(accounts_iter)?;
    let clock_info = next_account_info(accounts_iter)?;

    require_signer(user)?;
    require_clock_sysvar(clock_info)?;
    require_program_owner(user_account_info, program_id, "User account")?;
    require_program_owner(stake_pda_info, program_id, "Stake PDA")?;
    require_program_owner(program_state_info, program_id, "Program state")?;

    let (expected_user_pda, _) =
        Pubkey::find_program_address(&[b"user", user.key.as_ref()], program_id);
    if expected_user_pda != *user_account_info.key {
        solana_program::msg!("Invalid user account PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    let (expected_stake_pda, _) = derive_stake_pda(user.key, stake_index, program_id);
    if expected_stake_pda != *stake_pda_info.key {
        solana_program::msg!("Invalid stake PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    let state = load_program_state_checked(program_state_info, program_id)?;
    if state.is_paused {
        solana_program::msg!("Program is paused");
        return Err(ProgramError::Custom(100));
    }

    let mut user_account = load_user_account(user_account_info)?;

    // Prevent voting power manipulation after voting on active proposal
    let voted_on_active_standard = state.has_standard_proposal
        && state.standard_proposal.is_active
        && user_account.last_voted_standard_proposal == state.standard_proposal.proposed_at;
    let voted_on_active_critical = state.has_critical_proposal
        && state.critical_proposal.is_active
        && user_account.last_voted_critical_proposal == state.critical_proposal.proposed_at;
    let voted_on_active_upgrade = state.has_upgrade_proposal
        && state.upgrade_proposal.is_active
        && user_account.last_voted_upgrade_proposal == state.upgrade_proposal.proposed_at;

    if voted_on_active_standard || voted_on_active_critical || voted_on_active_upgrade {
        solana_program::msg!("Cannot extend lock after voting on active proposal");
        return Err(ProgramError::Custom(153));
    }

    let mut stake_pda = load_stake_pda(stake_pda_info)?;

    if user_account.owner != *user.key {
        solana_program::msg!("User account owner mismatch");
        return Err(ProgramError::InvalidAccountData);
    }

    if stake_pda.owner != *user.key {
        solana_program::msg!("Stake PDA owner mismatch");
        return Err(ProgramError::InvalidAccountData);
    }

    if stake_pda.is_closed || stake_pda.amount == 0 {
        solana_program::msg!("Stake is closed");
        return Err(ProgramError::InvalidAccountData);
    }

    let remaining = stake_pda.amount.saturating_sub(stake_pda.total_withdrawn);
    if remaining == 0 {
        solana_program::msg!("Stake fully withdrawn via partial unstake");
        return Err(ProgramError::InvalidAccountData);
    }

    if new_lock_duration_days <= stake_pda.lock_duration_days {
        solana_program::msg!(
            "New lock duration must be greater than current: {} days",
            stake_pda.lock_duration_days
        );
        return Err(ProgramError::InvalidArgument);
    }

    let clock_data = clock_info.data.borrow();
    let clock = deserialize_clock(&clock_data)?;

    if stake_pda.is_pending {
        solana_program::msg!("Cannot extend lock for pending stake - wait for activation");
        return Err(ProgramError::Custom(160));
    }

    // Calculate voting power change
    let old_voting = (remaining as u128)
        .checked_mul(stake_pda.voting_power_multiplier as u128)
        .and_then(|v| v.checked_div(1000))
        .map(|v| u64::try_from(v).unwrap_or(0))
        .unwrap_or(0);

    let new_lock_end =
        stake_pda.start_timestamp + (new_lock_duration_days as i64 * DEFAULT_SECONDS_PER_DAY);

    // Ensure new lock end is in the future to prevent voting power manipulation
    if new_lock_end <= clock.unix_timestamp {
        solana_program::msg!(
            "New lock end {} must be in the future (current: {})",
            new_lock_end,
            clock.unix_timestamp
        );
        return Err(ProgramError::Custom(161));
    }
    let new_multiplier = calculate_voting_multiplier_from_state(new_lock_duration_days, &state);

    stake_pda.lock_duration_days = new_lock_duration_days;
    stake_pda.lock_end_timestamp = new_lock_end;
    stake_pda.voting_power_multiplier = new_multiplier;
    stake_pda.serialize(&mut &mut stake_pda_info.data.borrow_mut()[..])?;

    let new_voting = (remaining as u128)
        .checked_mul(new_multiplier as u128)
        .and_then(|v| v.checked_div(1000))
        .map(|v| u64::try_from(v).unwrap_or(0))
        .unwrap_or(0);

    let voting_increase = new_voting.saturating_sub(old_voting);
    user_account.voting_power = user_account
        .voting_power
        .checked_add(voting_increase)
        .ok_or(ProgramError::InvalidAccountData)?;

    if state.has_standard_proposal || state.has_critical_proposal || state.has_upgrade_proposal {
        if user_account.snapshot_set_at == 0 {
            user_account.voting_power_snapshot =
                user_account.voting_power.saturating_sub(voting_increase);
        }
        user_account.snapshot_set_at = clock.unix_timestamp;
    }

    user_account.serialize(&mut &mut user_account_info.data.borrow_mut()[..])?;

    log_msg!("Lock extended to {} days", new_lock_duration_days);
    log_msg!("New multiplier: {}x", new_multiplier as f64 / 1000.0);

    Ok(())
}
