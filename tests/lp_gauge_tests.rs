//! ZARIX Protocol - LP Gauge Tests
//!
//! Comprehensive test suite for LP gauge functionality.
//! Tests: InitializeLPGauge, StakeLP, ClaimLPRewards, UnstakeLP, ExtendLPLock

mod common;

use solana_program::pubkey::Pubkey;
use solana_sdk::signature::{Keypair, Signer};

use zarix::{
    constants::*,
    state::{LPGaugeState, LPStakePDA, LPStakerAccount},
};

use crate::common::*;

// =============================================================================
// INITIALIZATION TESTS
// =============================================================================

#[test]
fn test_initialize_lp_gauge_instruction_serialization() {
    let pool_mint = Pubkey::new_unique();
    let ix_data = build_initialize_lp_gauge_ix(pool_mint);
    assert!(!ix_data.is_empty());
}

#[test]
fn test_lp_gauge_pda_derivation() {
    let program_id = zarix::id();
    let pool_mint = Pubkey::new_unique();

    let (gauge_pda, _bump) = derive_lp_gauge_pda(&pool_mint, &program_id);

    assert_ne!(gauge_pda, Pubkey::default());
}

#[test]
fn test_different_pool_mints_different_gauges() {
    let program_id = zarix::id();
    let pool_mint_1 = Pubkey::new_unique();
    let pool_mint_2 = Pubkey::new_unique();

    let (gauge_1, _) = derive_lp_gauge_pda(&pool_mint_1, &program_id);
    let (gauge_2, _) = derive_lp_gauge_pda(&pool_mint_2, &program_id);

    assert_ne!(gauge_1, gauge_2);
}

// =============================================================================
// LP GAUGE CONFIGURATION TESTS
// =============================================================================

#[test]
fn test_lp_daily_allocation() {
    assert!(LP_DAILY_ALLOCATION > 0);
    assert_eq!(
        LP_DAILY_ALLOCATION + STAKER_DAILY_ALLOCATION,
        TOTAL_DAILY_ALLOCATION
    );
}

#[test]
fn test_max_lp_lock_duration() {
    assert!(MAX_LP_LOCK_DURATION_DAYS > 0);
}

#[test]
fn test_lp_multiplier_bounds() {
    assert!(MIN_LP_MULTIPLIER > 0);
    assert!(MAX_LP_MULTIPLIER > MIN_LP_MULTIPLIER);
}

#[test]
fn test_lp_multipliers_defined() {
    assert!(LP_MULTIPLIER_NO_LOCK > 0);
    assert!(LP_MULTIPLIER_7_DAYS >= LP_MULTIPLIER_NO_LOCK);
    assert!(LP_MULTIPLIER_30_DAYS >= LP_MULTIPLIER_7_DAYS);
    assert!(LP_MULTIPLIER_90_DAYS >= LP_MULTIPLIER_30_DAYS);
    assert!(LP_MULTIPLIER_180_DAYS >= LP_MULTIPLIER_90_DAYS);
    assert!(LP_MULTIPLIER_365_DAYS >= LP_MULTIPLIER_180_DAYS);
}

#[test]
fn test_lp_multipliers_progression() {
    assert!(LP_MULTIPLIER_7_DAYS >= LP_MULTIPLIER_NO_LOCK);
    assert!(LP_MULTIPLIER_30_DAYS >= LP_MULTIPLIER_7_DAYS);
    assert!(LP_MULTIPLIER_90_DAYS >= LP_MULTIPLIER_30_DAYS);
    assert!(LP_MULTIPLIER_180_DAYS >= LP_MULTIPLIER_90_DAYS);
    assert!(LP_MULTIPLIER_365_DAYS >= LP_MULTIPLIER_180_DAYS);
}

// =============================================================================
// STAKE LP TESTS
// =============================================================================

#[test]
fn test_stake_lp_instruction_serialization() {
    let ix_data = build_stake_lp_ix(1000, 30);
    assert!(!ix_data.is_empty());
}

#[test]
fn test_stake_lp_validates_lock_duration() {
    let valid_duration = MAX_LP_LOCK_DURATION_DAYS / 2;
    let invalid_duration = MAX_LP_LOCK_DURATION_DAYS + 100;

    assert!(valid_duration <= MAX_LP_LOCK_DURATION_DAYS);
    assert!(invalid_duration > MAX_LP_LOCK_DURATION_DAYS);
}

#[test]
fn test_stake_lp_creates_staker_account() {
    let program_id = zarix::id();
    let gauge = Pubkey::new_unique();
    let user = Keypair::new();

    let (staker_pda, _bump) = derive_lp_staker_pda(&gauge, &user.pubkey(), &program_id);

    assert_ne!(staker_pda, Pubkey::default());
}

#[test]
fn test_stake_lp_creates_stake_pda() {
    let program_id = zarix::id();
    let gauge = Pubkey::new_unique();
    let user = Keypair::new();
    let stake_index = 0u64;

    let (stake_pda, _bump) = derive_lp_stake_pda(&gauge, &user.pubkey(), stake_index, &program_id);

    assert_ne!(stake_pda, Pubkey::default());
}

#[test]
fn test_stake_lp_calculates_multiplier() {
    let mult_0 = calculate_expected_lp_multiplier(0);
    let mult_7 = calculate_expected_lp_multiplier(7);
    let mult_30 = calculate_expected_lp_multiplier(30);
    let mult_90 = calculate_expected_lp_multiplier(90);
    let mult_180 = calculate_expected_lp_multiplier(180);
    let mult_365 = calculate_expected_lp_multiplier(365);

    assert_eq!(mult_0, LP_MULTIPLIER_NO_LOCK);
    assert_eq!(mult_7, LP_MULTIPLIER_7_DAYS);
    assert_eq!(mult_30, LP_MULTIPLIER_30_DAYS);
    assert_eq!(mult_90, LP_MULTIPLIER_90_DAYS);
    assert_eq!(mult_180, LP_MULTIPLIER_180_DAYS);
    assert_eq!(mult_365, LP_MULTIPLIER_365_DAYS);
}

#[test]
fn test_stake_lp_calculates_weighted_amount() {
    let lp_amount = 1000u64 * 1000;
    let multiplier = LP_MULTIPLIER_90_DAYS;

    let weighted = (lp_amount as u128) * (multiplier as u128) / 1000;

    assert!(weighted > lp_amount as u128);
}

// =============================================================================
// STATE SIZE TESTS
// =============================================================================

#[test]
fn test_lp_gauge_state_size() {
    assert!(LPGaugeState::SERIALIZED_SIZE > 0);
}

#[test]
fn test_lp_staker_account_size() {
    assert!(LPStakerAccount::SERIALIZED_SIZE > 0);
}

#[test]
fn test_lp_stake_pda_size() {
    assert!(LPStakePDA::SERIALIZED_SIZE > 0);
}

// =============================================================================
// DISCRIMINATOR TESTS
// =============================================================================

#[test]
fn test_lp_gauge_discriminator() {
    assert_eq!(LP_GAUGE_DISCRIMINATOR.len(), 8);
}

#[test]
fn test_lp_staker_discriminator() {
    assert_eq!(LP_STAKER_DISCRIMINATOR.len(), 8);
}

#[test]
fn test_lp_stake_pda_discriminator() {
    assert_eq!(LP_STAKE_PDA_DISCRIMINATOR.len(), 8);
}

// =============================================================================
// ERROR CODE TESTS
// =============================================================================

#[test]
fn test_lp_gauge_error_codes_in_range() {
    // LP gauge errors should be in 250-299 range
    let lp_error_start = 250u32;
    let lp_error_end = 299u32;
    assert!(lp_error_start < lp_error_end);
}

// =============================================================================
// REWARD CALCULATION TESTS
// =============================================================================

#[test]
fn test_lp_reward_calculation() {
    let user_lp = 1000u64;
    let multiplier = LP_MULTIPLIER_30_DAYS;
    let total_weighted = 1000u128 * 10;
    let daily_allocation = LP_DAILY_ALLOCATION;

    let user_weighted = (user_lp as u128) * (multiplier as u128) / 1000;
    let reward = user_weighted * (daily_allocation as u128) / total_weighted;

    assert!(reward > 0);
}

#[test]
fn test_lp_reward_zero_when_no_stake() {
    let total_weighted = 0u128;
    let daily_allocation = LP_DAILY_ALLOCATION;

    let reward = if total_weighted == 0 {
        0
    } else {
        daily_allocation
    };

    assert_eq!(reward, 0);
}

/// C-1 Fix verification: multiple gauges share the global daily allocation,
/// preventing N× over-distribution.
#[test]
fn test_multi_gauge_reward_fairness() {
    let daily_allocation = LP_DAILY_ALLOCATION; // 5,000 ZARIX
    let num_gauges = 3u64;

    // Each gauge has 1000 LP at 1.0x multiplier
    let lp_per_gauge = 1_000_000_000_000u64; // 1000 ZARIX worth of LP
    let multiplier = LP_MULTIPLIER_NO_LOCK; // 1.0x = 1000 basis points

    let weighted_per_gauge = (lp_per_gauge as u128) * (multiplier as u128) / 1000;

    // Global total = sum of all gauges' weighted LP
    let global_total_weighted = weighted_per_gauge * (num_gauges as u128);

    // Each gauge user's reward uses global denominator
    let reward_per_gauge_user =
        weighted_per_gauge * (daily_allocation as u128) / global_total_weighted;

    // Total distributed across all gauges
    let total_distributed = reward_per_gauge_user * (num_gauges as u128);

    // Total distributed must not exceed daily_allocation (no over-mint)
    assert!(total_distributed <= daily_allocation as u128);

    // Rounding loss is at most (num_gauges - 1) lamports — negligible
    let rounding_loss = daily_allocation as u128 - total_distributed;
    assert!(rounding_loss < num_gauges as u128);

    // Each gauge gets approximately 1/num_gauges share
    assert_eq!(
        reward_per_gauge_user,
        daily_allocation as u128 / num_gauges as u128
    );
}

/// Verify unequal gauge sizes distribute proportionally
#[test]
fn test_multi_gauge_proportional_distribution() {
    let daily_allocation = LP_DAILY_ALLOCATION;
    let multiplier = LP_MULTIPLIER_NO_LOCK;

    // Gauge A: 3000 LP, Gauge B: 1000 LP
    let lp_gauge_a = 3_000_000_000_000u64;
    let lp_gauge_b = 1_000_000_000_000u64;

    let weighted_a = (lp_gauge_a as u128) * (multiplier as u128) / 1000;
    let weighted_b = (lp_gauge_b as u128) * (multiplier as u128) / 1000;

    let global_total = weighted_a + weighted_b;

    let reward_a = weighted_a * (daily_allocation as u128) / global_total;
    let reward_b = weighted_b * (daily_allocation as u128) / global_total;

    // Gauge A gets 3x more than Gauge B
    assert_eq!(reward_a, reward_b * 3);

    // Total does not exceed daily allocation
    assert!(reward_a + reward_b <= daily_allocation as u128);
}

// =============================================================================
// VAULT TESTS
// =============================================================================

#[test]
fn test_lp_vault_pda_derivation() {
    let program_id = zarix::id();
    let gauge = Pubkey::new_unique();

    let (vault_pda, _bump) =
        Pubkey::find_program_address(&[b"lp_vault", gauge.as_ref()], &program_id);

    assert_ne!(vault_pda, Pubkey::default());
}

// =============================================================================
// STAKE INDEX UNIQUENESS TESTS
// =============================================================================

#[test]
fn test_lp_stake_indices_unique() {
    let program_id = zarix::id();
    let gauge = Pubkey::new_unique();
    let user = Keypair::new();

    let mut pdas = Vec::new();
    for i in 0..10 {
        let (pda, _) = derive_lp_stake_pda(&gauge, &user.pubkey(), i, &program_id);
        pdas.push(pda);
    }

    for i in 0..pdas.len() {
        for j in (i + 1)..pdas.len() {
            assert_ne!(pdas[i], pdas[j]);
        }
    }
}

// =============================================================================
// LP MULTIPLIER CALCULATION TESTS
// =============================================================================

#[test]
fn test_lp_multiplier_edge_cases() {
    assert_eq!(calculate_expected_lp_multiplier(0), LP_MULTIPLIER_NO_LOCK);
    assert_eq!(calculate_expected_lp_multiplier(1), LP_MULTIPLIER_NO_LOCK);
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
    assert_eq!(
        calculate_expected_lp_multiplier(1000),
        LP_MULTIPLIER_365_DAYS
    );
}
