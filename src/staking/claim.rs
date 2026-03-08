//! Claim Rewards Handler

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

/// Claim staking rewards for a specific stake
#[inline(never)]
pub fn claim_reward(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    stake_index: u64,
) -> ProgramResult {
    log_msg!("Instruction: ClaimReward for stake index {}", stake_index);

    let accounts_iter = &mut accounts.iter();
    let user = next_account_info(accounts_iter)?;
    let user_account_info = next_account_info(accounts_iter)?;
    let stake_pda_info = next_account_info(accounts_iter)?;
    let user_token_account = next_account_info(accounts_iter)?;
    let token_mint_info = next_account_info(accounts_iter)?;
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

    if token_mint_info.key != &state.token_mint {
        solana_program::msg!("Invalid token mint");
        return Err(ProgramError::InvalidAccountData);
    }

    if token_mint_info.owner != &spl_token::id() {
        solana_program::msg!("Token mint not owned by token program");
        return Err(ProgramError::IncorrectProgramId);
    }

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
        solana_program::msg!("Stake is closed or has no amount");
        return Err(ProgramError::InvalidAccountData);
    }

    let remaining_stake = stake_pda.amount.saturating_sub(stake_pda.total_withdrawn);
    if remaining_stake == 0 {
        solana_program::msg!("Stake fully withdrawn via partial unstake");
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

    // Activate stake if pending and grant voting power
    if stake_pda.is_pending && current_epoch >= stake_pda.activation_epoch {
        stake_pda.is_pending = false;
        log_msg!("Stake activated at epoch {}", stake_pda.activation_epoch);

        let remaining_stake = stake_pda.amount.saturating_sub(stake_pda.total_withdrawn);
        let stake_voting_power = (remaining_stake as u128)
            .checked_mul(stake_pda.voting_power_multiplier as u128)
            .and_then(|v| v.checked_div(1000))
            .ok_or(ProgramError::InvalidAccountData)?;
        user_account.voting_power = user_account
            .voting_power
            .checked_add(
                u64::try_from(stake_voting_power).map_err(|_| ProgramError::InvalidAccountData)?,
            )
            .ok_or(ProgramError::InvalidAccountData)?;
        log_msg!("Voting power granted: {}", stake_voting_power);
    }

    if stake_pda.is_pending {
        solana_program::msg!(
            "Stake pending activation. Will activate at epoch {}",
            stake_pda.activation_epoch
        );
        return Err(ProgramError::Custom(160));
    }

    let time_since_last_claim = clock.unix_timestamp - stake_pda.last_claim_timestamp;
    if time_since_last_claim < state.claim_period_seconds {
        solana_program::msg!(
            "Claim cooldown active. Wait {} more seconds",
            state.claim_period_seconds - time_since_last_claim
        );
        return Err(ProgramError::Custom(128));
    }

    if state.staker_reward_pool_balance == 0 {
        solana_program::msg!("Staker reward pool exhausted");
        return Err(ProgramError::Custom(1));
    }

    if state.staker_reward_pool_balance <= MINIMUM_POOL_FOR_GOVERNANCE {
        solana_program::msg!("Pool at governance reserve - claims paused");
        return Err(ProgramError::Custom(127));
    }

    let epoch_result = calculate_epoch_rewards(&stake_pda, &state, current_epoch);

    if !epoch_result.fully_processed {
        solana_program::msg!(
            "Batch processing: processed {} epochs, more remaining",
            epoch_result
                .last_processed_epoch
                .saturating_sub(stake_pda.last_reward_epoch)
        );
    }

    let total_accumulated = stake_pda
        .accumulated_rewards
        .checked_add(epoch_result.rewards)
        .ok_or(ProgramError::InvalidAccountData)?;

    if total_accumulated == 0 {
        if current_epoch <= stake_pda.last_reward_epoch + 1 {
            solana_program::msg!("Not enough time elapsed. Wait for next epoch.");
            return Err(ProgramError::InvalidAccountData);
        }
        solana_program::msg!("Calculated reward is 0");
        return Err(ProgramError::Custom(125));
    }

    let max_reward_cutoff = stake_pda
        .lock_end_timestamp
        .checked_add(MAX_REWARD_ACCRUAL_PERIOD)
        .ok_or(ProgramError::InvalidAccountData)?;

    // Accrual cutoff enforced at epoch level in calculate_epoch_rewards; log only here
    if clock.unix_timestamp > max_reward_cutoff {
        solana_program::msg!(
            "Past accrual window ({} years), processing remaining pre-cutoff epochs only",
            MAX_REWARD_ACCRUAL_YEARS
        );
    }

    let available_for_claim = state
        .staker_reward_pool_balance
        .saturating_sub(MINIMUM_POOL_FOR_GOVERNANCE);

    let total_rewards_u64 = if total_accumulated > available_for_claim {
        available_for_claim
    } else {
        total_accumulated
    };

    if total_rewards_u64 == 0 {
        solana_program::msg!("No rewards available for claim");
        return Err(ProgramError::Custom(125));
    }

    let (vault_pda, vault_bump) = Pubkey::find_program_address(&[b"vault"], program_id);
    if vault_pda != *vault_account_info.key {
        solana_program::msg!("Invalid vault PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    let _ = validate_token_account(user_token_account, user.key, &state.token_mint, "User")?;

    let new_total_supply = state
        .total_supply
        .checked_add(total_rewards_u64)
        .ok_or(ProgramError::InvalidAccountData)?;
    if new_total_supply > MAX_SUPPLY {
        solana_program::msg!("Supply cap reached");
        return Err(ProgramError::Custom(1));
    }

    state.staker_reward_pool_balance = state
        .staker_reward_pool_balance
        .checked_sub(total_rewards_u64)
        .ok_or(ProgramError::InvalidAccountData)?;
    state.total_supply = new_total_supply;
    state.serialize(&mut &mut program_state_info.data.borrow_mut()[..])?;

    let _old_last_epoch = stake_pda.last_reward_epoch;

    stake_pda.last_claim_timestamp = clock.unix_timestamp;
    stake_pda.last_reward_epoch = epoch_result.last_processed_epoch;
    // Preserve unpaid rewards: only clear the portion that was actually paid out.
    // If pool couldn't cover full amount, remainder stays claimable.
    let unpaid = total_accumulated.saturating_sub(total_rewards_u64);
    stake_pda.accumulated_rewards = unpaid;
    stake_pda.total_claimed_rewards = stake_pda
        .total_claimed_rewards
        .checked_add(total_rewards_u64)
        .ok_or(ProgramError::InvalidAccountData)?;
    stake_pda.serialize(&mut &mut stake_pda_info.data.borrow_mut()[..])?;

    user_account.total_earned_rewards = user_account
        .total_earned_rewards
        .checked_add(total_rewards_u64)
        .ok_or(ProgramError::InvalidAccountData)?;

    // Auto-reset stale VP snapshots (older than proposal expiry = 14 days)
    if user_account.snapshot_set_at > 0
        && clock.unix_timestamp - user_account.snapshot_set_at > PROPOSAL_EXPIRY_SECONDS
    {
        user_account.voting_power_snapshot = user_account.voting_power;
        user_account.snapshot_set_at = 0;
    }

    user_account.serialize(&mut &mut user_account_info.data.borrow_mut()[..])?;

    invoke_signed(
        &spl_token::instruction::mint_to(
            token_program.key,
            token_mint_info.key,
            user_token_account.key,
            &vault_pda,
            &[],
            total_rewards_u64,
        )?,
        &[
            token_mint_info.clone(),
            user_token_account.clone(),
            vault_account_info.clone(),
            token_program.clone(),
        ],
        &[&[b"vault", &[vault_bump]]],
    )?;

    log_msg!("Allocation claimed: {} ZARIX", total_rewards_u64);
    log_msg!(
        "Epochs claimed: {} to {}",
        _old_last_epoch + 1,
        epoch_result.last_processed_epoch
    );

    if !epoch_result.fully_processed {
        solana_program::msg!("More epochs pending! Call claim again.");
    }

    Ok(())
}
