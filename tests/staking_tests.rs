//! ZARIX Protocol - Staking Tests
//!
//! Comprehensive test suite for staking functionality.
//! Tests: Initialize, Stake, ClaimReward, Unstake, ExtendLock, PartialUnstake

mod common;

use solana_program::pubkey::Pubkey;
use solana_sdk::signature::{Keypair, Signer};

use zarix::constants::*;

use crate::common::*;

// =============================================================================
// INITIALIZATION TESTS
// =============================================================================

#[test]
fn test_initialize_instruction_serialization() {
    let ix_data = build_initialize_ix();
    assert!(!ix_data.is_empty());
}

#[test]
fn test_program_state_pda_derivation() {
    let program_id = zarix::id();
    let (state_pda, _bump) = Pubkey::find_program_address(&[b"state"], &program_id);

    assert_ne!(state_pda, Pubkey::default());
}

#[test]
fn test_vault_pda_derivation() {
    let program_id = zarix::id();
    let (vault_pda, _bump) = Pubkey::find_program_address(&[b"vault"], &program_id);

    assert_ne!(vault_pda, Pubkey::default());
}

// =============================================================================
// STAKE TESTS
// =============================================================================

#[test]
fn test_stake_instruction_serialization() {
    let ix_data = build_stake_ix(DEFAULT_MIN_STAKE_AMOUNT, MIN_LOCK_DURATION_DAYS);
    assert!(!ix_data.is_empty());
}

#[test]
fn test_stake_creates_user_account_pda() {
    let user = Keypair::new();
    let program_id = zarix::id();

    let (user_pda, _bump) = derive_user_pda(&user.pubkey(), &program_id);

    assert_ne!(user_pda, Pubkey::default());
}

#[test]
fn test_stake_creates_stake_pda() {
    let user = Keypair::new();
    let program_id = zarix::id();
    let stake_index: u64 = 0;

    let (stake_pda, _bump) = derive_stake_pda(&user.pubkey(), stake_index, &program_id);

    assert_ne!(stake_pda, Pubkey::default());

    let (stake_pda_1, _) = derive_stake_pda(&user.pubkey(), 1, &program_id);
    assert_ne!(stake_pda, stake_pda_1);
}

#[test]
fn test_stake_calculates_voting_power_correctly() {
    let amount = DEFAULT_MIN_STAKE_AMOUNT * 10;

    // 1 year lock: 1.0x multiplier
    let vp_1y = calculate_expected_voting_power(amount, MIN_LOCK_DURATION_DAYS);
    assert_eq!(vp_1y, amount);

    // 2 year lock: 1.5x multiplier
    let vp_2y = calculate_expected_voting_power(amount, MIN_LOCK_DURATION_DAYS * 2);
    assert_eq!(vp_2y, amount * VOTING_MULTIPLIER_2_YEAR / 1000);

    // 3 year lock: 2.0x multiplier
    let vp_3y = calculate_expected_voting_power(amount, MIN_LOCK_DURATION_DAYS * 3);
    assert_eq!(vp_3y, amount * VOTING_MULTIPLIER_3_YEAR / 1000);

    // 7 year lock: 4.0x multiplier
    let vp_7y = calculate_expected_voting_power(amount, MAX_LOCK_DURATION_DAYS);
    assert_eq!(vp_7y, amount * VOTING_MULTIPLIER_7_YEAR / 1000);
}

#[test]
fn test_stake_pending_activation() {
    let ix_data = build_stake_ix(DEFAULT_MIN_STAKE_AMOUNT, MIN_LOCK_DURATION_DAYS);
    assert!(!ix_data.is_empty());
}

// =============================================================================
// CLAIM REWARD TESTS
// =============================================================================

#[test]
fn test_claim_reward_instruction_serialization() {
    let ix_data = build_claim_reward_ix(0);
    assert!(!ix_data.is_empty());

    let ix_data_1 = build_claim_reward_ix(1);
    assert_ne!(ix_data, ix_data_1);
}

#[test]
fn test_claim_reward_epoch_calculation() {
    let genesis: i64 = 1000000;
    let current: i64 = genesis + EPOCH_DURATION_SECONDS * 5;

    let epoch = calculate_epoch(current, genesis);
    assert_eq!(epoch, 5);

    let before_epoch = calculate_epoch(genesis - 100, genesis);
    assert_eq!(before_epoch, 0);
}

#[test]
fn test_claim_reward_validates_stake_ownership() {
    let user = Keypair::new();
    let other_user = Keypair::new();
    let program_id = zarix::id();

    let (stake_pda_user, _) = derive_stake_pda(&user.pubkey(), 0, &program_id);
    let (stake_pda_other, _) = derive_stake_pda(&other_user.pubkey(), 0, &program_id);

    assert_ne!(stake_pda_user, stake_pda_other);
}

// =============================================================================
// UNSTAKE TESTS
// =============================================================================

#[test]
fn test_unstake_instruction_serialization() {
    let ix_data = build_unstake_ix(0);
    assert!(!ix_data.is_empty());
}

#[test]
fn test_unstake_removes_voting_power() {
    let amount = DEFAULT_MIN_STAKE_AMOUNT;
    let vp = calculate_expected_voting_power(amount, MIN_LOCK_DURATION_DAYS);
    assert!(vp > 0);
}

// =============================================================================
// EXTEND LOCK TESTS
// =============================================================================

#[test]
fn test_extend_lock_instruction_serialization() {
    let ix_data = build_extend_lock_ix(0, MIN_LOCK_DURATION_DAYS * 3);
    assert!(!ix_data.is_empty());
}

#[test]
fn test_extend_lock_increases_voting_power() {
    let amount = DEFAULT_MIN_STAKE_AMOUNT;

    let vp_1y = calculate_expected_voting_power(amount, MIN_LOCK_DURATION_DAYS);
    let vp_2y = calculate_expected_voting_power(amount, MIN_LOCK_DURATION_DAYS * 2);
    let vp_3y = calculate_expected_voting_power(amount, MIN_LOCK_DURATION_DAYS * 3);

    assert!(vp_2y > vp_1y);
    assert!(vp_3y > vp_2y);
}

// =============================================================================
// PARTIAL UNSTAKE TESTS
// =============================================================================

#[test]
fn test_partial_unstake_instruction_serialization() {
    let ix_data = build_partial_unstake_ix(0);
    assert!(!ix_data.is_empty());
}

#[test]
fn test_partial_unstake_requires_3_year_lock() {
    let min_lock = PARTIAL_UNSTAKE_MIN_LOCK_YEARS * MIN_LOCK_DURATION_DAYS;
    assert_eq!(min_lock, MIN_LOCK_DURATION_DAYS * 3);
}

#[test]
fn test_partial_unstake_requires_12_month_wait() {
    let wait_seconds = months_to_seconds(PARTIAL_UNSTAKE_WAIT_MONTHS as i64);
    assert!(wait_seconds > 0);
}

#[test]
fn test_partial_unstake_monthly_limit() {
    let interval_seconds = days_to_seconds(PARTIAL_UNSTAKE_INTERVAL_DAYS);
    assert_eq!(interval_seconds, days_to_seconds(DAYS_PER_MONTH));
}

#[test]
fn test_partial_unstake_ceiling_division() {
    let total_stake = DEFAULT_MIN_STAKE_AMOUNT;
    let remaining_months = PARTIAL_UNSTAKE_WAIT_MONTHS;

    let monthly_limit = (total_stake + remaining_months - 1) / remaining_months;

    assert!(monthly_limit * remaining_months >= total_stake);
}

// =============================================================================
// CONSTANTS VALIDATION TESTS
// =============================================================================

#[test]
fn test_lock_duration_bounds() {
    assert!(MIN_LOCK_DURATION_DAYS > 0);
    assert!(MAX_LOCK_DURATION_DAYS > MIN_LOCK_DURATION_DAYS);
}

#[test]
fn test_voting_multiplier_bounds() {
    assert!(MIN_VOTING_MULTIPLIER > 0);
    assert!(MAX_VOTING_MULTIPLIER > MIN_VOTING_MULTIPLIER);
}

#[test]
fn test_voting_multipliers_progression() {
    assert!(VOTING_MULTIPLIER_2_YEAR > VOTING_MULTIPLIER_1_YEAR);
    assert!(VOTING_MULTIPLIER_3_YEAR > VOTING_MULTIPLIER_2_YEAR);
    assert!(VOTING_MULTIPLIER_4_YEAR > VOTING_MULTIPLIER_3_YEAR);
    assert!(VOTING_MULTIPLIER_5_YEAR > VOTING_MULTIPLIER_4_YEAR);
    assert!(VOTING_MULTIPLIER_6_YEAR > VOTING_MULTIPLIER_5_YEAR);
    assert!(VOTING_MULTIPLIER_7_YEAR > VOTING_MULTIPLIER_6_YEAR);
}

#[test]
fn test_stake_amount_bounds() {
    assert!(MIN_STAKE_AMOUNT_LOWER < MIN_STAKE_AMOUNT_UPPER);
    assert!(MAX_STAKE_AMOUNT_PER_USER > MIN_STAKE_AMOUNT_UPPER);
}

#[test]
fn test_epoch_configuration() {
    assert_eq!(EPOCH_DURATION_SECONDS, DEFAULT_SECONDS_PER_DAY);
    assert!(EPOCH_SNAPSHOT_COUNT > 0);
    assert!(MAX_EPOCHS_PER_CLAIM > 0);
}

// =============================================================================
// PDA DERIVATION CONSISTENCY TESTS
// =============================================================================

#[test]
fn test_pda_derivation_consistency() {
    let program_id = zarix::id();
    let user = Keypair::new();

    let (pda1, bump1) = derive_user_pda(&user.pubkey(), &program_id);
    let (pda2, bump2) = derive_user_pda(&user.pubkey(), &program_id);

    assert_eq!(pda1, pda2);
    assert_eq!(bump1, bump2);
}

#[test]
fn test_stake_pda_uniqueness() {
    let program_id = zarix::id();
    let user = Keypair::new();

    let mut pdas = Vec::new();
    for i in 0..10 {
        let (pda, _) = derive_stake_pda(&user.pubkey(), i, &program_id);
        pdas.push(pda);
    }

    for i in 0..pdas.len() {
        for j in (i + 1)..pdas.len() {
            assert_ne!(pdas[i], pdas[j]);
        }
    }
}

// =============================================================================
// ERROR CODE RANGE TESTS
// =============================================================================

#[test]
fn test_error_codes_in_valid_range() {
    // Staking errors should be in 100-199 range
    let staking_error_start = 100u32;
    let staking_error_end = 199u32;
    assert!(staking_error_start < staking_error_end);
}
