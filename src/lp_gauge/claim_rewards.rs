//! Claim LP Rewards Handler

use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program::invoke_signed,
    program_error::ProgramError,
    pubkey::Pubkey,
};

use crate::constants::*;
use crate::log_msg;
use crate::state::*;
use crate::utils::*;

/// Claim LP staking rewards for a specific stake
#[inline(never)]
pub fn claim_lp_rewards(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    stake_index: u64,
) -> ProgramResult {
    log_msg!("Instruction: ClaimLPAllocations for stake #{}", stake_index);

    let accounts_iter = &mut accounts.iter();
    let user = next_account_info(accounts_iter)?;
    let lp_staker_info = next_account_info(accounts_iter)?;
    let lp_stake_pda_info = next_account_info(accounts_iter)?;
    let lp_gauge_info = next_account_info(accounts_iter)?;
    let user_token_account = next_account_info(accounts_iter)?;
    let token_mint_info = next_account_info(accounts_iter)?;
    let program_state_info = next_account_info(accounts_iter)?;
    let token_program = next_account_info(accounts_iter)?;
    let clock_info = next_account_info(accounts_iter)?;
    let vault_account_info = next_account_info(accounts_iter)?;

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

    if token_mint_info.key != &state.token_mint {
        solana_program::msg!("Invalid token mint");
        return Err(ProgramError::InvalidAccountData);
    }

    if token_mint_info.owner != &spl_token::id() {
        solana_program::msg!("Token mint not owned by token program");
        return Err(ProgramError::IncorrectProgramId);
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
        // Deactivated gauges still allow claim + unstake.
        // Only new stakes are blocked on deactivated gauges.
        solana_program::msg!("LP Gauge deactivated, claiming allowed, new stakes blocked");
    }

    // Check governance authorization (warn but allow claim on deactivated)
    let mut is_authorized = false;
    for i in 0..state.authorized_gauge_count as usize {
        if state.authorized_gauges[i] == gauge_state.pool_mint {
            is_authorized = true;
            break;
        }
    }
    if !is_authorized {
        // Allow claim on deauthorized gauge so users can withdraw earned rewards.
        solana_program::msg!(
            "LP gauge deauthorized by governance, claiming still allowed for existing stakers"
        );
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

    let clock_data = clock_info.data.borrow();
    let clock = deserialize_clock(&clock_data)?;

    process_epoch_transition_if_needed(&mut state, clock.unix_timestamp);

    // Guard against clock manipulation
    if clock.unix_timestamp < lp_stake.last_claim_timestamp {
        solana_program::msg!("Invalid timestamp: clock before last claim");
        return Err(ProgramError::Custom(130));
    }

    let time_elapsed = clock.unix_timestamp - lp_stake.last_claim_timestamp;
    if time_elapsed < state.claim_period_seconds {
        solana_program::msg!(
            "Claim cooldown active. Wait {} more seconds",
            state.claim_period_seconds - time_elapsed
        );
        return Err(ProgramError::Custom(128));
    }
    let days_elapsed = (time_elapsed / DEFAULT_SECONDS_PER_DAY).max(1);

    if state.lp_reward_pool_balance == 0 {
        solana_program::msg!("LP reward pool exhausted");
        return Err(ProgramError::Custom(1));
    }

    let current_total_weighted = if state.global_total_weighted_lp > 0 {
        state.global_total_weighted_lp
    } else {
        solana_program::msg!("No weighted LP across all gauges");
        return Err(ProgramError::Custom(125));
    };

    let daily_lp_allocation =
        get_lp_allocation_from_ratio(state.staker_reward_percentage, state.current_halving_phase);
    let daily_reward = calculate_lp_daily_reward(
        lp_stake.lp_amount,
        lp_stake.lock_multiplier,
        current_total_weighted,
        daily_lp_allocation,
    )?;

    let time_based_rewards = (daily_reward as u128)
        .checked_mul(days_elapsed as u128)
        .ok_or(ProgramError::InvalidAccountData)?;

    // Include accumulated_rewards settled at old rate from extend_lock
    let total_rewards = time_based_rewards
        .checked_add(lp_stake.accumulated_rewards as u128)
        .ok_or(ProgramError::InvalidAccountData)?;

    gauge_state.last_distribution_timestamp = clock.unix_timestamp;

    let total_rewards_u64 = match u64::try_from(total_rewards) {
        Ok(reward) => {
            if reward > state.lp_reward_pool_balance {
                state.lp_reward_pool_balance
            } else {
                reward
            }
        }
        Err(_) => state.lp_reward_pool_balance,
    };

    if total_rewards_u64 == 0 {
        solana_program::msg!("Calculated reward is 0");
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

    state.lp_reward_pool_balance = state
        .lp_reward_pool_balance
        .checked_sub(total_rewards_u64)
        .ok_or(ProgramError::InvalidAccountData)?;
    state.total_supply = new_total_supply;
    state.serialize(&mut &mut program_state_info.data.borrow_mut()[..])?;

    // Only advance last_claim_timestamp proportionally to the paid fraction.
    // If pool can only partially pay, unpaid time is preserved for next claim.
    let total_rewards_full = u64::try_from(total_rewards).unwrap_or(u64::MAX);
    if total_rewards_u64 >= total_rewards_full {
        // Fully paid: advance timestamp to now, clear accumulated
        lp_stake.last_claim_timestamp = clock.unix_timestamp;
        lp_stake.accumulated_rewards = 0;
    } else {
        // Partially paid: advance timestamp proportionally
        let paid_fraction_seconds = (time_elapsed as u128)
            .checked_mul(total_rewards_u64 as u128)
            .and_then(|v| v.checked_div(total_rewards_full as u128))
            .unwrap_or(0) as i64;
        lp_stake.last_claim_timestamp = lp_stake
            .last_claim_timestamp
            .saturating_add(paid_fraction_seconds);
        // Keep unpaid accumulated portion
        let unpaid = total_rewards_full.saturating_sub(total_rewards_u64);
        lp_stake.accumulated_rewards = unpaid.min(lp_stake.accumulated_rewards);
        log_msg!(
            "Partial LP payout: advanced timestamp by {} of {} seconds",
            paid_fraction_seconds,
            time_elapsed
        );
    }
    lp_stake.total_earned_rewards = lp_stake
        .total_earned_rewards
        .checked_add(total_rewards_u64)
        .ok_or(ProgramError::InvalidAccountData)?;
    lp_stake.serialize(&mut &mut lp_stake_pda_info.data.borrow_mut()[..])?;

    lp_staker.total_earned_rewards = lp_staker
        .total_earned_rewards
        .checked_add(total_rewards_u64)
        .ok_or(ProgramError::InvalidAccountData)?;
    lp_staker.serialize(&mut &mut lp_staker_info.data.borrow_mut()[..])?;

    gauge_state.serialize(&mut &mut lp_gauge_info.data.borrow_mut()[..])?;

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

    log_msg!(
        "LP Stake #{} allocation claimed: {} ZARIX for {} days",
        stake_index,
        total_rewards_u64,
        days_elapsed
    );

    Ok(())
}
