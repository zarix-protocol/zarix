//! Unstake Tokens Handler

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

/// Unstake tokens after lock period expires
#[inline(never)]
pub fn unstake(program_id: &Pubkey, accounts: &[AccountInfo], stake_index: u64) -> ProgramResult {
    log_msg!("Instruction: Unstake from stake index {}", stake_index);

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
        solana_program::msg!("Stake is already closed");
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
        stake_pda.serialize(&mut &mut stake_pda_info.data.borrow_mut()[..])?;
    }

    if clock.unix_timestamp < stake_pda.lock_end_timestamp {
        let remaining_seconds = stake_pda.lock_end_timestamp - clock.unix_timestamp;
        let remaining_days = remaining_seconds / DEFAULT_SECONDS_PER_DAY;
        solana_program::msg!(
            "Lock period not complete. {} days remaining.",
            remaining_days
        );
        return Err(ProgramError::Custom(120));
    }

    if !stake_pda.is_pending {
        let epoch_result = calculate_epoch_rewards(&stake_pda, &state, current_epoch);
        let unclaimed_rewards = stake_pda
            .accumulated_rewards
            .saturating_add(epoch_result.rewards);

        if unclaimed_rewards > 0 {
            if state.staker_reward_pool_balance > MINIMUM_POOL_FOR_GOVERNANCE {
                solana_program::msg!(
                    "ERROR: {} ZARIX unclaimed rewards detected!",
                    unclaimed_rewards
                );
                solana_program::msg!("Please claim rewards before unstake to avoid losing them");
                return Err(ProgramError::Custom(122));
            }
            solana_program::msg!(
                "Reserve mode: forfeiting {} unclaimed rewards to allow unstake",
                unclaimed_rewards
            );
        }
    }

    let amount_to_unstake = stake_pda
        .amount
        .checked_sub(stake_pda.total_withdrawn)
        .ok_or(ProgramError::InvalidAccountData)?;

    if amount_to_unstake == 0 {
        solana_program::msg!("No tokens available to unstake");
        return Err(ProgramError::InvalidAccountData);
    }

    if vault_pda != *vault_account_info.key {
        solana_program::msg!("Invalid vault PDA for signing");
        return Err(ProgramError::InvalidAccountData);
    }

    // Calculate voting power to remove (use remaining balance, not initial)
    // Skip VP subtraction if stake was just activated, VP was never granted
    let old_voting_power = if !stake_pda.is_pending && !was_activated {
        (amount_to_unstake as u128)
            .checked_mul(stake_pda.voting_power_multiplier as u128)
            .and_then(|v| v.checked_div(1000))
            .map(|v| u64::try_from(v).unwrap_or(0))
            .unwrap_or(0)
    } else {
        0
    };

    invoke_signed(
        &spl_token::instruction::transfer(
            token_program.key,
            program_vault_info.key,
            user_token_account.key,
            &vault_pda,
            &[],
            amount_to_unstake,
        )?,
        &[
            program_vault_info.clone(),
            user_token_account.clone(),
            vault_account_info.clone(),
            token_program.clone(),
        ],
        &[&[b"vault", &[vault_bump]]],
    )?;

    user_account.active_stake_count = user_account.active_stake_count.saturating_sub(1);
    user_account.total_staked_amount = user_account
        .total_staked_amount
        .saturating_sub(amount_to_unstake);
    if old_voting_power > 0 {
        user_account.voting_power = user_account.voting_power.saturating_sub(old_voting_power);
    }
    if user_account.active_stake_count == 0 {
        user_account.first_stake_timestamp = 0;
    }
    user_account.serialize(&mut &mut user_account_info.data.borrow_mut()[..])?;

    if stake_pda.is_pending {
        state.pending_network_stake = state
            .pending_network_stake
            .checked_sub(amount_to_unstake)
            .ok_or(ProgramError::InvalidAccountData)?;
    } else {
        state.total_network_staked = state
            .total_network_staked
            .checked_sub(amount_to_unstake)
            .ok_or(ProgramError::InvalidAccountData)?;
    }
    state.serialize(&mut &mut program_state_info.data.borrow_mut()[..])?;

    // Close stake PDA and refund rent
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

    log_msg!("Unstaked {} ZARIX", amount_to_unstake);
    log_msg!("Refunded {} lamports rent", stake_pda_lamports);

    Ok(())
}
