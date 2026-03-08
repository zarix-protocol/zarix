//! Extend LP Lock Duration Handler

use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
};

use crate::constants::*;
use crate::log_msg;
use crate::state::*;
use crate::utils::*;

/// Extend LP lock duration for a specific stake
#[inline(never)]
pub fn extend_lp_lock(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    stake_index: u64,
    new_lock_duration_days: u64,
) -> ProgramResult {
    log_msg!(
        "Instruction: ExtendLPLock stake #{} to {} days",
        stake_index,
        new_lock_duration_days
    );

    if new_lock_duration_days > MAX_LP_LOCK_DURATION_DAYS {
        solana_program::msg!("LP lock duration max is {} days", MAX_LP_LOCK_DURATION_DAYS);
        return Err(ProgramError::InvalidArgument);
    }

    let accounts_iter = &mut accounts.iter();
    let user = next_account_info(accounts_iter)?;
    let lp_staker_info = next_account_info(accounts_iter)?;
    let lp_stake_pda_info = next_account_info(accounts_iter)?;
    let lp_gauge_info = next_account_info(accounts_iter)?;
    let program_state_info = next_account_info(accounts_iter)?;
    let clock_info = next_account_info(accounts_iter)?;

    require_signer(user)?;
    require_clock_sysvar(clock_info)?;
    require_program_owner(lp_gauge_info, program_id, "LP Gauge")?;
    require_program_owner(lp_staker_info, program_id, "LP Staker")?;
    require_program_owner(lp_stake_pda_info, program_id, "LP Stake PDA")?;
    require_program_owner(program_state_info, program_id, "Program state")?;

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
        solana_program::msg!("LP Gauge is not active, only unstake allowed");
        return Err(ProgramError::Custom(251));
    }

    let mut is_authorized = false;
    for i in 0..state.authorized_gauge_count as usize {
        if state.authorized_gauges[i] == gauge_state.pool_mint {
            is_authorized = true;
            break;
        }
    }
    if !is_authorized {
        solana_program::msg!("LP gauge deactivated by governance, only unstake allowed");
        return Err(ProgramError::Custom(251));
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
    let lp_staker = LPStakerAccount::try_from_slice(&staker_data)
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
    let mut lp_stake = if stake_data.len() >= LPStakePDA::SERIALIZED_SIZE {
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
        solana_program::msg!("LP stake is closed");
        return Err(ProgramError::InvalidAccountData);
    }

    if lp_stake.lp_amount == 0 {
        solana_program::msg!("No LP tokens in this stake");
        return Err(ProgramError::InvalidAccountData);
    }

    if new_lock_duration_days <= lp_stake.lock_duration_days {
        solana_program::msg!("New lock duration must be greater than current");
        return Err(ProgramError::InvalidArgument);
    }

    let clock_data = clock_info.data.borrow();
    let clock = deserialize_clock(&clock_data)?;

    let new_lock_end =
        clock.unix_timestamp + (new_lock_duration_days as i64 * DEFAULT_SECONDS_PER_DAY);
    if new_lock_end <= clock.unix_timestamp {
        solana_program::msg!("Lock end overflow, invalid duration");
        return Err(ProgramError::InvalidArgument);
    }
    if new_lock_end <= lp_stake.lock_end_timestamp {
        solana_program::msg!("New lock end must extend beyond current lock end");
        return Err(ProgramError::InvalidArgument);
    }

    // Settle accrued rewards at OLD rate before changing multiplier
    let time_elapsed = clock.unix_timestamp - lp_stake.last_claim_timestamp;
    if time_elapsed > 0 && state.global_total_weighted_lp > 0 {
        let days_elapsed = (time_elapsed / DEFAULT_SECONDS_PER_DAY).max(1) as u64;
        let daily_lp_allocation = get_lp_allocation_from_ratio(
            state.staker_reward_percentage,
            state.current_halving_phase,
        );
        let old_daily_reward = calculate_lp_daily_reward(
            lp_stake.lp_amount,
            lp_stake.lock_multiplier,               // OLD multiplier
            state.global_total_weighted_lp as u128, // current global (pre-weight-update)
            daily_lp_allocation,
        )?;
        let settled_rewards = (old_daily_reward as u128)
            .checked_mul(days_elapsed as u128)
            .and_then(|v| u64::try_from(v).ok())
            .unwrap_or(u64::MAX);
        lp_stake.accumulated_rewards = lp_stake.accumulated_rewards.saturating_add(settled_rewards);
        // Reset timestamp: new accrual starts from now at the new rate
        lp_stake.last_claim_timestamp = clock.unix_timestamp;
        log_msg!(
            "Settled {} rewards at old {}x rate before extend",
            settled_rewards,
            lp_stake.lock_multiplier as f64 / 1000.0
        );
    }

    // Calculate weighted LP change
    let old_weighted = (lp_stake.lp_amount as u128)
        .checked_mul(lp_stake.lock_multiplier as u128)
        .and_then(|v| v.checked_div(1000))
        .ok_or(ProgramError::InvalidAccountData)?;
    let new_multiplier = calculate_lp_multiplier_from_state(new_lock_duration_days, &state);
    let new_weighted = (lp_stake.lp_amount as u128)
        .checked_mul(new_multiplier as u128)
        .and_then(|v| v.checked_div(1000))
        .ok_or(ProgramError::InvalidAccountData)?;

    gauge_state.total_weighted_lp = gauge_state
        .total_weighted_lp
        .saturating_sub(old_weighted)
        .checked_add(new_weighted)
        .ok_or(ProgramError::InvalidAccountData)?;
    gauge_state.serialize(&mut &mut lp_gauge_info.data.borrow_mut()[..])?;

    state.global_total_weighted_lp = state
        .global_total_weighted_lp
        .saturating_sub(old_weighted)
        .checked_add(new_weighted)
        .ok_or(ProgramError::InvalidAccountData)?;
    state.serialize(&mut &mut program_state_info.data.borrow_mut()[..])?;

    lp_stake.lock_duration_days = new_lock_duration_days;
    lp_stake.lock_end_timestamp = new_lock_end;
    lp_stake.lock_multiplier = new_multiplier;
    lp_stake.serialize(&mut &mut lp_stake_pda_info.data.borrow_mut()[..])?;

    log_msg!(
        "LP stake #{} lock extended to {} days, {}x multiplier",
        stake_index,
        new_lock_duration_days,
        new_multiplier as f64 / 1000.0
    );

    Ok(())
}
