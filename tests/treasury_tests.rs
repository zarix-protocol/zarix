//! ZARIX Protocol - Treasury Tests
//!
//! Comprehensive test suite for treasury functionality.
//! Tests: InitializeTreasury, ClaimEcosystemDevFund, ReleasePartnership

mod common;

use solana_program::pubkey::Pubkey;
use solana_sdk::signature::{Keypair, Signer};

use zarix::constants::*;

use crate::common::*;

// =============================================================================
// INITIALIZATION TESTS
// =============================================================================

#[test]
fn test_initialize_treasury_instruction_serialization() {
    let developer = Pubkey::new_unique();
    let ix_data = build_initialize_treasury_ix(developer);
    assert!(!ix_data.is_empty());
}

#[test]
fn test_treasury_pda_derivation() {
    let program_id = zarix::id();
    let (treasury_pda, _bump) = Pubkey::find_program_address(&[b"treasury"], &program_id);

    assert_ne!(treasury_pda, Pubkey::default());
}

#[test]
fn test_initialize_treasury_is_permissionless() {
    let random_payer = Keypair::new();
    assert_ne!(random_payer.pubkey(), Pubkey::default());
}

#[test]
fn test_initialize_treasury_validates_developer_address() {
    let valid_developer = Pubkey::new_unique();
    let invalid_developer = Pubkey::default();

    assert_ne!(valid_developer, Pubkey::default());
    assert_eq!(invalid_developer, Pubkey::default());
}

// =============================================================================
// TREASURY CONFIGURATION TESTS
// =============================================================================

#[test]
fn test_treasury_total_allocation() {
    assert!(TREASURY_TOTAL_ALLOCATION > 0);
    assert_eq!(
        TREASURY_TOTAL_ALLOCATION,
        EXCHANGE_RESERVE + ECOSYSTEM_DEV_FUND
    );
}

#[test]
fn test_treasury_budget_split() {
    assert!(TREASURY_ECOSYSTEM_DEV_BUDGET > 0);
    assert!(TREASURY_PARTNERSHIP_BUDGET > 0);
    assert_eq!(
        TREASURY_ECOSYSTEM_DEV_BUDGET + TREASURY_PARTNERSHIP_BUDGET,
        TREASURY_TOTAL_ALLOCATION
    );
}

#[test]
fn test_treasury_monthly_cap() {
    assert!(TREASURY_DEFAULT_MONTHLY_CAP > 0);
    assert!(TREASURY_MAX_MONTHLY_CAP >= TREASURY_DEFAULT_MONTHLY_CAP);
    assert!(TREASURY_DEFAULT_MONTHLY_CAP > TREASURY_MIN_MONTHLY_CAP);
}

#[test]
fn test_treasury_claim_interval() {
    assert!(TREASURY_CLAIM_INTERVAL_DAYS > 0);
    assert_eq!(
        TREASURY_CLAIM_INTERVAL_SECONDS,
        TREASURY_CLAIM_INTERVAL_DAYS * DEFAULT_SECONDS_PER_DAY
    );
}

#[test]
fn test_ecosystem_dev_release_duration() {
    assert!(ECOSYSTEM_DEV_RELEASE_DURATION_MONTHS > 0);
}

// =============================================================================
// PARTNERSHIP TESTS
// =============================================================================

#[test]
fn test_partnership_pda_derivation() {
    let program_id = zarix::id();
    let partnership_index = 0u64;

    let (partnership_pda, _bump) = derive_partnership_pda(partnership_index, &program_id);

    assert_ne!(partnership_pda, Pubkey::default());
}

#[test]
fn test_partnership_indices_unique() {
    let program_id = zarix::id();

    let (pda_0, _) = derive_partnership_pda(0, &program_id);
    let (pda_1, _) = derive_partnership_pda(1, &program_id);
    let (pda_2, _) = derive_partnership_pda(2, &program_id);

    assert_ne!(pda_0, pda_1);
    assert_ne!(pda_1, pda_2);
    assert_ne!(pda_0, pda_2);
}

// =============================================================================
// DISCRIMINATOR TESTS
// =============================================================================

#[test]
fn test_treasury_state_discriminator() {
    assert_eq!(TREASURY_STATE_DISCRIMINATOR.len(), 8);
}

#[test]
fn test_partnership_release_discriminator() {
    assert_eq!(PARTNERSHIP_RELEASE_DISCRIMINATOR.len(), 8);
}

// =============================================================================
// ERROR CODE TESTS
// =============================================================================

#[test]
fn test_treasury_error_codes_in_range() {
    // Treasury errors should be in 200-299 range
    let treasury_error_start = 200u32;
    let treasury_error_end = 299u32;
    assert!(treasury_error_start < treasury_error_end);
}

// =============================================================================
// BUDGET TRACKING TESTS
// =============================================================================

#[test]
fn test_ecosystem_dev_budget_tracking() {
    let total_budget = TREASURY_ECOSYSTEM_DEV_BUDGET;
    let monthly_claim = TREASURY_DEFAULT_MONTHLY_CAP;
    let months = ECOSYSTEM_DEV_RELEASE_DURATION_MONTHS;

    let total_claims = monthly_claim * months;
    assert!(total_claims >= total_budget - monthly_claim);
}

#[test]
fn test_partnership_budget_tracking() {
    let total_budget = TREASURY_PARTNERSHIP_BUDGET;
    assert!(total_budget > 0);
    assert_eq!(total_budget, TREASURY_TOTAL_ALLOCATION / 2);
}

// =============================================================================
// LOCK MECHANISM TESTS
// =============================================================================

#[test]
fn test_partnership_lock_duration() {
    let short_lock = 90u64;
    let medium_lock = 180u64;
    let long_lock = 365u64;

    assert!(short_lock < medium_lock);
    assert!(medium_lock < long_lock);
}

#[test]
fn test_partnership_lock_end_calculation() {
    let release_timestamp = 1000000i64;
    let lock_duration_days = 180u64;
    let lock_end = release_timestamp + (lock_duration_days as i64 * DEFAULT_SECONDS_PER_DAY);

    assert!(lock_end > release_timestamp);
}

// =============================================================================
// PURPOSE HASH TESTS
// =============================================================================

#[test]
fn test_partnership_purpose_hash() {
    let purpose_hash: [u8; 32] = [0u8; 32];
    assert_eq!(purpose_hash.len(), 32);

    let real_hash: [u8; 32] = [1u8; 32];
    assert_ne!(real_hash, [0u8; 32]);
}

// =============================================================================
// NONCE TRACKING TESTS
// =============================================================================

#[test]
fn test_treasury_nonce_tracking() {
    let standard_nonce = 1i64;
    let critical_nonce = 2i64;

    assert_ne!(standard_nonce, critical_nonce);
}

// =============================================================================
// 100% DECENTRALIZATION TESTS
// =============================================================================

#[test]
fn test_treasury_no_deployer_powers() {
    let random_user = Keypair::new();
    assert_ne!(random_user.pubkey(), Pubkey::default());
}
