//! Partial Unstake Handler

use borsh::BorshSerialize;
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program::invoke_signed,
    program_error::ProgramError,
    pubkey::Pubkey,
};

use crate::constants::*;
use crate::log_msg;
use crate::utils::*;

/// Partial unstake for stakers with 3+ year locks (after 12 months)
#[inline(never)]
pub fn partial_unstake(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    stake_index: u64,
) -> ProgramResult {
    log_msg!(
        "Instruction: PartialUnstake from stake index {}",
        stake_index
    );

    let accounts_iter = &mut accounts.iter();
    let user = next_account_info(accounts_iter)?;
    let user_account_info = next_account_info(accounts_iter)?;
    let stake_pda_info = next_account_info(accounts_iter)?;
    let user_token_account = next_account_info(accounts_iter)?;
    let program_vault_info = next_account_info(accounts_iter)?;
    let program_state_info = next_account_info(accounts_iter)?;
    let token_program = next_account_info(accounts_iter)?;
    let clock_info = next_account_info(accounts_iter)?;
    let vault_account_info = next_account_info(accounts_iter)?;

    require_signer(user)?;
    require_clock_sysvar(clock_info)?;
    require_token_program(token_program)?;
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

    let mut state = load_program_state_checked(program_state_info, program_id)?;
    if state.is_paused {
        solana_program::msg!("Program is paused");
        return Err(ProgramError::Custom(100));
    }

    let _ = validate_token_account(user_token_account, user.key, &state.token_mint, "User")?;
    let (vault_pda, vault_bump) = Pubkey::find_program_address(&[b"vault"], program_id);
    let _ = validate_token_account(program_vault_info, &vault_pda, &state.token_mint, "Vault")?;

    let mut user_account = load_user_account(user_account_info)?;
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

    let clock_data = clock_info.data.borrow();
    let clock = deserialize_clock(&clock_data)?;

    if clock.unix_timestamp < state.genesis_timestamp {
        solana_program::msg!("Invalid time: Clock is before program genesis");
        return Err(ProgramError::Custom(130));
    }

    process_epoch_transition_if_needed(&mut state, clock.unix_timestamp);

    let current_epoch = calculate_current_epoch(clock.unix_timestamp, state.genesis_timestamp);

    let was_activated = activate_stake_if_needed(&mut stake_pda, current_epoch);
    if was_activated {
        // Grant voting power on stake activation
        let current_remaining = stake_pda.amount.saturating_sub(stake_pda.total_withdrawn);
        let activation_voting_power = (current_remaining as u128)
            .checked_mul(stake_pda.voting_power_multiplier as u128)
            .and_then(|v| v.checked_div(1000))
            .ok_or(ProgramError::InvalidAccountData)?;
        user_account.voting_power = user_account
            .voting_power
            .checked_add(
                u64::try_from(activation_voting_power)
                    .map_err(|_| ProgramError::InvalidAccountData)?,
            )
            .ok_or(ProgramError::InvalidAccountData)?;
        log_msg!(
            "Voting power granted on activation: {}",
            activation_voting_power
        );
        stake_pda.serialize(&mut &mut stake_pda_info.data.borrow_mut()[..])?;
    }

    // Require 3+ year lock
    let min_lock_days = PARTIAL_UNSTAKE_MIN_LOCK_YEARS * MIN_LOCK_DURATION_DAYS;
    if stake_pda.lock_duration_days < min_lock_days {
        solana_program::msg!(
            "Partial unstake requires {}+ year lock",
            PARTIAL_UNSTAKE_MIN_LOCK_YEARS
        );
        return Err(ProgramError::Custom(150));
    }

    // Require 12 months staking period
    let twelve_months_seconds =
        (PARTIAL_UNSTAKE_WAIT_MONTHS as i64) * DAYS_PER_MONTH * DEFAULT_SECONDS_PER_DAY;
    let elapsed_since_stake = clock.unix_timestamp - stake_pda.start_timestamp;
    if elapsed_since_stake < twelve_months_seconds {
        let remaining_days =
            (twelve_months_seconds - elapsed_since_stake) / DEFAULT_SECONDS_PER_DAY;
        solana_program::msg!(
            "Partial unstake available after 12 months. {} days remaining",
            remaining_days
        );
        return Err(ProgramError::Custom(151));
    }

    // Require 30 days since last partial unstake
    let time_since_last_unstake = clock.unix_timestamp - stake_pda.last_partial_unstake_timestamp;
    if stake_pda.last_partial_unstake_timestamp > 0
        && time_since_last_unstake < PARTIAL_UNSTAKE_INTERVAL_DAYS * DEFAULT_SECONDS_PER_DAY
    {
        let remaining_days = (PARTIAL_UNSTAKE_INTERVAL_DAYS * DEFAULT_SECONDS_PER_DAY
            - time_since_last_unstake)
            / DEFAULT_SECONDS_PER_DAY;
        solana_program::msg!(
            "Can only unstake once per month. {} days remaining",
            remaining_days
        );
        return Err(ProgramError::Custom(152));
    }

    let remaining_stake = stake_pda
        .amount
        .checked_sub(stake_pda.total_withdrawn)
        .ok_or(ProgramError::InvalidAccountData)?;

    if remaining_stake == 0 {
        solana_program::msg!("No tokens remaining to unstake");
        return Err(ProgramError::InvalidAccountData);
    }

    let epoch_result = calculate_epoch_rewards(&stake_pda, &state, current_epoch);
    let unclaimed_rewards = stake_pda
        .accumulated_rewards
        .saturating_add(epoch_result.rewards);
    if unclaimed_rewards > 0 {
        // Check if claim is possible (pool not at governance reserve)
        let claim_possible = state.staker_reward_pool_balance > MINIMUM_POOL_FOR_GOVERNANCE;
        if claim_possible {
            // Normal path: force user to claim first
            solana_program::msg!(
                "ERROR: {} ZARIX unclaimed rewards detected!",
                unclaimed_rewards
            );
            solana_program::msg!(
                "Please claim rewards before partial unstake to avoid losing them"
            );
            return Err(ProgramError::Custom(122));
        }
        // Reserve mode: can't claim, so preserve rewards and allow unstake.
        // Rewards are saved in accumulated_rewards for later claim when pool refills.
        solana_program::msg!(
            "Reserve mode: preserving {} unclaimed rewards for later claim",
            unclaimed_rewards
        );
        stake_pda.accumulated_rewards = unclaimed_rewards;
        stake_pda.last_reward_epoch = epoch_result.last_processed_epoch;
        stake_pda.serialize(&mut &mut stake_pda_info.data.borrow_mut()[..])?;
    }

    // Ceiling division ensures users can always withdraw remaining tokens
    let total_lock_months = stake_pda.lock_duration_days / 30;
    let elapsed_months = (elapsed_since_stake / (30 * DEFAULT_SECONDS_PER_DAY)) as u64;
    let remaining_months = total_lock_months.saturating_sub(elapsed_months).max(1);

    // Ceiling division: (a + b - 1) / b ensures minimum 1 token if any balance exists
    let monthly_limit = remaining_stake
        .checked_add(remaining_months.saturating_sub(1))
        .ok_or(ProgramError::InvalidAccountData)?
        / remaining_months;

    if vault_pda != *vault_account_info.key {
        solana_program::msg!("Invalid vault PDA for signing");
        return Err(ProgramError::InvalidAccountData);
    }

    invoke_signed(
        &spl_token::instruction::transfer(
            token_program.key,
            program_vault_info.key,
            user_token_account.key,
            &vault_pda,
            &[],
            monthly_limit,
        )?,
        &[
            program_vault_info.clone(),
            user_token_account.clone(),
            vault_account_info.clone(),
            token_program.clone(),
        ],
        &[&[b"vault", &[vault_bump]]],
    )?;

    // Calculate voting power reduction
    let old_remaining = remaining_stake;
    let old_voting = (old_remaining as u128)
        .checked_mul(stake_pda.voting_power_multiplier as u128)
        .and_then(|v| v.checked_div(1000))
        .map(|v| u64::try_from(v).unwrap_or(0))
        .unwrap_or(0);

    stake_pda.total_withdrawn = stake_pda
        .total_withdrawn
        .checked_add(monthly_limit)
        .ok_or(ProgramError::InvalidAccountData)?;
    stake_pda.last_partial_unstake_timestamp = clock.unix_timestamp;
    stake_pda.serialize(&mut &mut stake_pda_info.data.borrow_mut()[..])?;

    let new_remaining = stake_pda.amount.saturating_sub(stake_pda.total_withdrawn);
    let new_voting = (new_remaining as u128)
        .checked_mul(stake_pda.voting_power_multiplier as u128)
        .and_then(|v| v.checked_div(1000))
        .map(|v| u64::try_from(v).unwrap_or(0))
        .unwrap_or(0);
    let voting_reduction = old_voting.saturating_sub(new_voting);

    user_account.voting_power = user_account.voting_power.saturating_sub(voting_reduction);
    user_account.total_staked_amount = user_account
        .total_staked_amount
        .saturating_sub(monthly_limit);
    user_account.serialize(&mut &mut user_account_info.data.borrow_mut()[..])?;

    if stake_pda.is_pending {
        state.pending_network_stake = state
            .pending_network_stake
            .checked_sub(monthly_limit)
            .ok_or(ProgramError::InvalidAccountData)?;
    } else {
        state.total_network_staked = state
            .total_network_staked
            .checked_sub(monthly_limit)
            .ok_or(ProgramError::InvalidAccountData)?;
    }
    state.serialize(&mut &mut program_state_info.data.borrow_mut()[..])?;

    // Close stake if fully withdrawn
    if new_remaining == 0 {
        log_msg!("Final partial unstake - closing stake account");

        user_account.active_stake_count = user_account.active_stake_count.saturating_sub(1);
        if user_account.active_stake_count == 0 {
            user_account.first_stake_timestamp = 0;
        }
        user_account.serialize(&mut &mut user_account_info.data.borrow_mut()[..])?;

        let stake_data_len = stake_pda_info.data_len();
        let mut stake_data = stake_pda_info.data.borrow_mut();
        for byte in stake_data.iter_mut().take(stake_data_len) {
            *byte = 0;
        }
        drop(stake_data);

        let stake_pda_lamports = stake_pda_info.lamports();
        **stake_pda_info.lamports.borrow_mut() = 0;
        **user.lamports.borrow_mut() = user
            .lamports()
            .checked_add(stake_pda_lamports)
            .ok_or(ProgramError::InvalidAccountData)?;

        log_msg!("Stake account closed, rent refunded");
    }

    log_msg!("Partial Unstake: {} ZARIX", monthly_limit);
    log_msg!("Remaining stake: {} ZARIX", new_remaining);

    Ok(())
}
