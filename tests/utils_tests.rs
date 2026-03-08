//! ZARIX Protocol - Utility and Edge Case Tests
//!
//! Comprehensive test suite for utility functions and edge cases.
//! Tests: Constants, Calculations, Epoch System, Halving, Discriminators

mod common;

use solana_program::pubkey::Pubkey;
use solana_sdk::signature::{Keypair, Signer};

use zarix::constants::*;

use crate::common::*;

// =============================================================================
// COMPILE-TIME ASSERTION VERIFICATION
// =============================================================================

#[test]
fn test_initial_supply_within_max() {
    assert!(INITIAL_SUPPLY <= MAX_SUPPLY);
}

#[test]
fn test_allocations_sum_to_max_supply() {
    let sum = COMMUNITY_AIRDROP_ALLOCATION
        + EXCHANGE_RESERVE
        + ECOSYSTEM_DEV_FUND
        + NETWORK_PARTICIPATION_POOL;

    assert_eq!(sum, MAX_SUPPLY);
}

#[test]
fn test_treasury_budgets_sum_correctly() {
    let sum = TREASURY_ECOSYSTEM_DEV_BUDGET + TREASURY_PARTNERSHIP_BUDGET;
    assert_eq!(sum, TREASURY_TOTAL_ALLOCATION);
}

#[test]
fn test_treasury_equals_reserve_plus_dev() {
    let sum = EXCHANGE_RESERVE + ECOSYSTEM_DEV_FUND;
    assert_eq!(sum, TREASURY_TOTAL_ALLOCATION);
}

// =============================================================================
// TOKEN ECONOMICS TESTS
// =============================================================================

#[test]
fn test_max_supply() {
    assert!(MAX_SUPPLY > 0);
}

#[test]
fn test_initial_supply() {
    assert_eq!(INITIAL_SUPPLY, 0);
}

#[test]
fn test_allocation_breakdown() {
    assert!(COMMUNITY_AIRDROP_ALLOCATION > 0);
    assert!(EXCHANGE_RESERVE > 0);
    assert!(ECOSYSTEM_DEV_FUND > 0);
    assert!(NETWORK_PARTICIPATION_POOL > 0);
}

#[test]
fn test_daily_allocation() {
    assert!(TOTAL_DAILY_ALLOCATION > 0);
    assert_eq!(
        STAKER_DAILY_ALLOCATION + LP_DAILY_ALLOCATION,
        TOTAL_DAILY_ALLOCATION
    );
}

// =============================================================================
// HALVING TESTS
// =============================================================================

#[test]
fn test_halving_period() {
    assert!(HALVING_PERIOD_DAYS > 0);
    assert_eq!(
        HALVING_PERIOD_SECONDS,
        HALVING_PERIOD_DAYS * DEFAULT_SECONDS_PER_DAY
    );
}

#[test]
fn test_halving_divisor() {
    assert_eq!(HALVING_DIVISOR, 2);
}

#[test]
fn test_minimum_daily_rate() {
    assert!(MINIMUM_DAILY_RATE > 0);
    assert!(MINIMUM_DAILY_RATE < TOTAL_DAILY_ALLOCATION);
}

#[test]
fn test_halving_phases() {
    let phase_a = TOTAL_DAILY_ALLOCATION;
    let phase_b = phase_a / HALVING_DIVISOR;
    let phase_c = phase_b / HALVING_DIVISOR;
    let phase_d = phase_c / HALVING_DIVISOR;

    assert!(phase_a > phase_b);
    assert!(phase_b > phase_c);
    assert!(phase_c > phase_d);
    assert!(phase_d >= MINIMUM_DAILY_RATE);
}

// =============================================================================
// EPOCH SYSTEM TESTS
// =============================================================================

#[test]
fn test_epoch_duration() {
    assert_eq!(EPOCH_DURATION_SECONDS, DEFAULT_SECONDS_PER_DAY);
}

#[test]
fn test_epoch_snapshot_count() {
    assert!(EPOCH_SNAPSHOT_COUNT > 0);
}

#[test]
fn test_max_epochs_per_claim() {
    assert!(MAX_EPOCHS_PER_CLAIM > 0);
}

#[test]
fn test_epoch_calculation() {
    let genesis = 1000000i64;

    let time_0 = genesis;
    assert_eq!(calculate_epoch(time_0, genesis), 0);

    let time_1 = genesis + EPOCH_DURATION_SECONDS;
    assert_eq!(calculate_epoch(time_1, genesis), 1);

    let time_10 = genesis + EPOCH_DURATION_SECONDS * 10;
    assert_eq!(calculate_epoch(time_10, genesis), 10);

    let before = genesis - 1000;
    assert_eq!(calculate_epoch(before, genesis), 0);
}

// =============================================================================
// TIME CONSTANT TESTS
// =============================================================================

#[test]
fn test_days_per_month() {
    assert!(DAYS_PER_MONTH > 0);
}

#[test]
fn test_max_reward_accrual() {
    assert!(MAX_REWARD_ACCRUAL_YEARS > 0);
    assert_eq!(
        MAX_REWARD_ACCRUAL_PERIOD,
        MAX_REWARD_ACCRUAL_YEARS * SECONDS_PER_YEAR
    );
}

// =============================================================================
// DISCRIMINATOR TESTS
// =============================================================================

#[test]
fn test_all_discriminators_unique() {
    let discriminators = [
        PROGRAM_STATE_DISCRIMINATOR,
        USER_ACCOUNT_DISCRIMINATOR,
        STAKE_PDA_DISCRIMINATOR,
        LP_GAUGE_DISCRIMINATOR,
        LP_STAKER_DISCRIMINATOR,
        LP_STAKE_PDA_DISCRIMINATOR,
        TREASURY_STATE_DISCRIMINATOR,
        PARTNERSHIP_RELEASE_DISCRIMINATOR,
        AIRDROP_STATE_DISCRIMINATOR,
        CLAIM_RECORD_DISCRIMINATOR,
        PENDING_UPGRADE_DISCRIMINATOR,
    ];

    for i in 0..discriminators.len() {
        for j in (i + 1)..discriminators.len() {
            assert_ne!(discriminators[i], discriminators[j]);
        }
    }
}

#[test]
fn test_discriminators_are_correct_size() {
    assert_eq!(PROGRAM_STATE_DISCRIMINATOR.len(), 8);
    assert_eq!(USER_ACCOUNT_DISCRIMINATOR.len(), 8);
    assert_eq!(STAKE_PDA_DISCRIMINATOR.len(), 8);
    assert_eq!(LP_GAUGE_DISCRIMINATOR.len(), 8);
    assert_eq!(LP_STAKER_DISCRIMINATOR.len(), 8);
    assert_eq!(LP_STAKE_PDA_DISCRIMINATOR.len(), 8);
    assert_eq!(TREASURY_STATE_DISCRIMINATOR.len(), 8);
    assert_eq!(PARTNERSHIP_RELEASE_DISCRIMINATOR.len(), 8);
    assert_eq!(AIRDROP_STATE_DISCRIMINATOR.len(), 8);
    assert_eq!(CLAIM_RECORD_DISCRIMINATOR.len(), 8);
}

#[test]
fn test_discriminator_prefixes() {
    // ZARIX prefix: 0x5A, 0x41, 0x52, 0x49, 0x58 = "ZARIX"
    let zarix_prefix = [0x5A, 0x41, 0x52, 0x49, 0x58];

    assert_eq!(&PROGRAM_STATE_DISCRIMINATOR[0..5], &zarix_prefix);
    assert_eq!(&USER_ACCOUNT_DISCRIMINATOR[0..5], &zarix_prefix);
    assert_eq!(&STAKE_PDA_DISCRIMINATOR[0..5], &zarix_prefix);
    assert_eq!(&LP_GAUGE_DISCRIMINATOR[0..5], &zarix_prefix);
    assert_eq!(&LP_STAKER_DISCRIMINATOR[0..5], &zarix_prefix);
    assert_eq!(&LP_STAKE_PDA_DISCRIMINATOR[0..5], &zarix_prefix);
    assert_eq!(&TREASURY_STATE_DISCRIMINATOR[0..5], &zarix_prefix);
    assert_eq!(&PARTNERSHIP_RELEASE_DISCRIMINATOR[0..5], &zarix_prefix);
    assert_eq!(&AIRDROP_STATE_DISCRIMINATOR[0..5], &zarix_prefix);
    assert_eq!(&CLAIM_RECORD_DISCRIMINATOR[0..5], &zarix_prefix);
}

// =============================================================================
// PROGRAM ID TESTS
// =============================================================================

#[test]
fn test_program_id() {
    let program_id = zarix::id();
    assert_ne!(program_id, Pubkey::default());

    let expected = ZARIX_PROGRAM_ID;
    assert_eq!(program_id.to_string(), expected);
}

#[test]
fn test_metaplex_program_id() {
    assert_ne!(METAPLEX_TOKEN_METADATA_PROGRAM_ID, Pubkey::default());
}

#[test]
fn test_associated_token_program_id() {
    assert_ne!(ASSOCIATED_TOKEN_PROGRAM_ID, Pubkey::default());
}

// =============================================================================
// VOTING POWER CALCULATION TESTS
// =============================================================================

#[test]
fn test_voting_power_calculation_1_year() {
    let amount = DEFAULT_MIN_STAKE_AMOUNT;
    let vp = calculate_expected_voting_power(amount, MIN_LOCK_DURATION_DAYS);
    assert_eq!(vp, amount);
}

#[test]
fn test_voting_power_calculation_7_year() {
    let amount = DEFAULT_MIN_STAKE_AMOUNT;
    let vp = calculate_expected_voting_power(amount, MAX_LOCK_DURATION_DAYS);
    assert_eq!(vp, amount * VOTING_MULTIPLIER_7_YEAR / 1000);
}

#[test]
fn test_voting_power_intermediate_years() {
    let amount = DEFAULT_MIN_STAKE_AMOUNT;

    let vp_1 = calculate_expected_voting_power(amount, MIN_LOCK_DURATION_DAYS);
    let vp_2 = calculate_expected_voting_power(amount, MIN_LOCK_DURATION_DAYS * 2);
    let vp_3 = calculate_expected_voting_power(amount, MIN_LOCK_DURATION_DAYS * 3);
    let vp_4 = calculate_expected_voting_power(amount, MIN_LOCK_DURATION_DAYS * 4);
    let vp_5 = calculate_expected_voting_power(amount, MIN_LOCK_DURATION_DAYS * 5);
    let vp_6 = calculate_expected_voting_power(amount, MIN_LOCK_DURATION_DAYS * 6);
    let vp_7 = calculate_expected_voting_power(amount, MIN_LOCK_DURATION_DAYS * 7);

    assert!(vp_2 > vp_1);
    assert!(vp_3 > vp_2);
    assert!(vp_4 > vp_3);
    assert!(vp_5 > vp_4);
    assert!(vp_6 > vp_5);
    assert!(vp_7 > vp_6);
}

// =============================================================================
// LP MULTIPLIER CALCULATION TESTS
// =============================================================================

#[test]
fn test_lp_multiplier_edge_boundaries() {
    assert_eq!(calculate_expected_lp_multiplier(0), LP_MULTIPLIER_NO_LOCK);
    assert_eq!(calculate_expected_lp_multiplier(6), LP_MULTIPLIER_NO_LOCK);
    assert_eq!(calculate_expected_lp_multiplier(7), LP_MULTIPLIER_7_DAYS);
    assert_eq!(calculate_expected_lp_multiplier(29), LP_MULTIPLIER_7_DAYS);
    assert_eq!(calculate_expected_lp_multiplier(30), LP_MULTIPLIER_30_DAYS);
    assert_eq!(calculate_expected_lp_multiplier(89), LP_MULTIPLIER_30_DAYS);
    assert_eq!(calculate_expected_lp_multiplier(90), LP_MULTIPLIER_90_DAYS);
    assert_eq!(calculate_expected_lp_multiplier(179), LP_MULTIPLIER_90_DAYS);
    assert_eq!(
        calculate_expected_lp_multiplier(180),
        LP_MULTIPLIER_180_DAYS
    );
    assert_eq!(
        calculate_expected_lp_multiplier(364),
        LP_MULTIPLIER_180_DAYS
    );
    assert_eq!(
        calculate_expected_lp_multiplier(365),
        LP_MULTIPLIER_365_DAYS
    );
}

// =============================================================================
// TIME HELPER TESTS
// =============================================================================

#[test]
fn test_days_to_seconds() {
    assert_eq!(days_to_seconds(1), DEFAULT_SECONDS_PER_DAY);
    assert_eq!(days_to_seconds(7), 7 * DEFAULT_SECONDS_PER_DAY);
    assert_eq!(
        days_to_seconds(DAYS_PER_MONTH),
        DAYS_PER_MONTH * DEFAULT_SECONDS_PER_DAY
    );
}

#[test]
fn test_months_to_seconds() {
    assert_eq!(
        months_to_seconds(1),
        DAYS_PER_MONTH * DEFAULT_SECONDS_PER_DAY
    );
    assert_eq!(
        months_to_seconds(12),
        12 * DAYS_PER_MONTH * DEFAULT_SECONDS_PER_DAY
    );
}

#[test]
fn test_years_to_seconds() {
    assert_eq!(years_to_seconds(1), SECONDS_PER_YEAR);
    assert_eq!(years_to_seconds(7), 7 * SECONDS_PER_YEAR);
}

// =============================================================================
// TIER REWARD HELPER TESTS
// =============================================================================

#[test]
fn test_get_tier_reward_valid() {
    assert_eq!(get_tier_reward(1), AIRDROP_TIER_1_REWARD);
    assert_eq!(get_tier_reward(2), AIRDROP_TIER_2_REWARD);
    assert_eq!(get_tier_reward(3), AIRDROP_TIER_3_REWARD);
    assert_eq!(get_tier_reward(4), AIRDROP_TIER_4_REWARD);
}

#[test]
fn test_get_tier_reward_invalid() {
    assert_eq!(get_tier_reward(0), 0);
    assert_eq!(get_tier_reward(5), 0);
    assert_eq!(get_tier_reward(255), 0);
}

// =============================================================================
// PDA DERIVATION EDGE CASES
// =============================================================================

#[test]
fn test_pda_with_max_stake_index() {
    let program_id = zarix::id();
    let user = Keypair::new();
    let max_index = u64::MAX;

    let (pda, _bump) = derive_stake_pda(&user.pubkey(), max_index, &program_id);
    assert_ne!(pda, Pubkey::default());
}

#[test]
fn test_pda_with_zero_index() {
    let program_id = zarix::id();
    let user = Keypair::new();

    let (pda, _bump) = derive_stake_pda(&user.pubkey(), 0, &program_id);
    assert_ne!(pda, Pubkey::default());
}

// =============================================================================
// GOVERNANCE RESERVE TESTS
// =============================================================================

#[test]
fn test_governance_reserve_percentage() {
    assert!(GOVERNANCE_RESERVE_PERCENTAGE > 0);
}

#[test]
fn test_minimum_pool_for_governance() {
    assert!(MINIMUM_POOL_FOR_GOVERNANCE > 0);
}

#[test]
fn test_emergency_governance_threshold() {
    assert!(EMERGENCY_GOVERNANCE_THRESHOLD > 0);
}

// =============================================================================
// BASIS POINTS TESTS
// =============================================================================

#[test]
fn test_basis_points() {
    assert!(BASIS_POINTS > 0);
}

// =============================================================================
// PARTIAL UNSTAKE CONFIGURATION TESTS
// =============================================================================

#[test]
fn test_partial_unstake_min_lock() {
    assert!(PARTIAL_UNSTAKE_MIN_LOCK_YEARS > 0);
}

#[test]
fn test_partial_unstake_wait_period() {
    assert!(PARTIAL_UNSTAKE_WAIT_MONTHS > 0);
}

#[test]
fn test_partial_unstake_interval() {
    assert!(PARTIAL_UNSTAKE_INTERVAL_DAYS > 0);
}

// =============================================================================
// DEFAULT CONFIGURATION TESTS
// =============================================================================

#[test]
fn test_default_min_stake_amount() {
    assert!(DEFAULT_MIN_STAKE_AMOUNT > 0);
}

#[test]
fn test_default_claim_period() {
    assert!(DEFAULT_CLAIM_PERIOD_DAYS > 0);
    assert_eq!(
        DEFAULT_CLAIM_PERIOD_SECONDS,
        DEFAULT_CLAIM_PERIOD_DAYS * DEFAULT_SECONDS_PER_DAY
    );
}

#[test]
fn test_default_staker_percentage() {
    assert!(DEFAULT_STAKER_PERCENTAGE >= MIN_STAKER_PERCENTAGE);
    assert!(DEFAULT_STAKER_PERCENTAGE <= MAX_STAKER_PERCENTAGE);
}

#[test]
fn test_default_quorum_percent() {
    assert!(DEFAULT_QUORUM_PERCENT >= MIN_QUORUM_PERCENT);
    assert!(DEFAULT_QUORUM_PERCENT <= MAX_QUORUM_PERCENT);
}

// =============================================================================
// TESTING MODE VERIFICATION
// =============================================================================

#[test]
fn test_testing_mode_constant() {
    // TESTING_MODE should be a boolean
    let _ = TESTING_MODE;
}

#[test]
fn test_testing_mode_affects_voter_counts() {
    assert!(MIN_VOTERS_STANDARD_FLOOR < MIN_VOTERS_SUPERMAJORITY_FLOOR);
}
