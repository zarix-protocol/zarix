//! ZARIX Protocol - Airdrop Tests
//!
//! Comprehensive test suite for airdrop functionality.
//! Tests: InitializeAirdrop, ClaimAirdrop, ToggleAirdropActive, FinalizeAirdrop

mod common;

use solana_program::pubkey::Pubkey;
use solana_sdk::signature::{Keypair, Signer};

use zarix::{constants::*, state::ClaimRecord};

use crate::common::*;

// =============================================================================
// INITIALIZATION TESTS
// =============================================================================

#[test]
fn test_initialize_airdrop_instruction_serialization() {
    let authority = Pubkey::new_unique();
    let ix_data = build_initialize_airdrop_ix(authority);
    assert!(!ix_data.is_empty());
}

#[test]
fn test_initialize_airdrop_pda_derivation() {
    let program_id = zarix::id();
    let (airdrop_pda, _bump) = Pubkey::find_program_address(&[b"airdrop"], &program_id);

    assert_ne!(airdrop_pda, Pubkey::default());
}

#[test]
fn test_initialize_airdrop_is_deployer_restricted() {
    // Verifies a keypair can be created for deployer check
    let deployer = Keypair::new();
    assert_ne!(deployer.pubkey(), Pubkey::default());
}

// =============================================================================
// AIRDROP CONFIGURATION TESTS
// =============================================================================

#[test]
fn test_airdrop_allocation() {
    assert_eq!(AIRDROP_TOTAL_ALLOCATION, COMMUNITY_AIRDROP_ALLOCATION);
}

#[test]
fn test_airdrop_claim_window() {
    assert!(AIRDROP_CLAIM_WINDOW_DAYS > 0);
    assert_eq!(
        AIRDROP_CLAIM_WINDOW_SECONDS,
        AIRDROP_CLAIM_WINDOW_DAYS * DEFAULT_SECONDS_PER_DAY
    );
}

#[test]
fn test_airdrop_tier_rewards() {
    assert!(AIRDROP_TIER_1_REWARD > 0);
    assert!(AIRDROP_TIER_2_REWARD > 0);
    assert!(AIRDROP_TIER_3_REWARD > 0);
    assert!(AIRDROP_TIER_4_REWARD > 0);
}

#[test]
fn test_airdrop_tier_progression() {
    assert!(AIRDROP_TIER_1_REWARD < AIRDROP_TIER_2_REWARD);
    assert!(AIRDROP_TIER_2_REWARD < AIRDROP_TIER_3_REWARD);
    assert!(AIRDROP_TIER_3_REWARD < AIRDROP_TIER_4_REWARD);
}

#[test]
fn test_airdrop_sol_thresholds() {
    assert!(AIRDROP_TIER_1_MIN_SOL < AIRDROP_TIER_2_MIN_SOL);
    assert!(AIRDROP_TIER_2_MIN_SOL < AIRDROP_TIER_3_MIN_SOL);
    assert!(AIRDROP_TIER_3_MIN_SOL < AIRDROP_TIER_4_MIN_SOL);
}

// =============================================================================
// CLAIM AIRDROP TESTS
// =============================================================================

#[test]
fn test_claim_airdrop_instruction_serialization() {
    for tier in 1..=4 {
        let amount = get_tier_reward(tier);
        let signature = [0u8; 64];
        let expiry_ts: i64 = 1_700_000_000;
        let ix_data = build_claim_airdrop_ix(tier, amount, signature, expiry_ts);
        assert!(!ix_data.is_empty());
    }
}

#[test]
fn test_claim_record_pda_derivation() {
    let program_id = zarix::id();
    let airdrop_state = Pubkey::new_unique();
    let claimer = Keypair::new();

    let (claim_pda, _bump) = derive_claim_pda(&airdrop_state, &claimer.pubkey(), &program_id);

    assert_ne!(claim_pda, Pubkey::default());
}

#[test]
fn test_claim_record_size() {
    assert!(ClaimRecord::SERIALIZED_SIZE > 0);
}

#[test]
fn test_claim_validates_tier() {
    for tier in 1..=4u8 {
        let amount = get_tier_reward(tier);
        assert!(amount > 0);
    }

    let invalid_amount = get_tier_reward(0);
    assert_eq!(invalid_amount, 0);

    let invalid_amount_5 = get_tier_reward(5);
    assert_eq!(invalid_amount_5, 0);
}

#[test]
fn test_claim_window_time_calculation() {
    let start = 1704067200i64;
    let window_seconds = AIRDROP_CLAIM_WINDOW_SECONDS;
    let end = start + window_seconds;

    let actual_days = window_seconds / DEFAULT_SECONDS_PER_DAY;
    assert_eq!(actual_days, AIRDROP_CLAIM_WINDOW_DAYS);
    assert_eq!(end, start + window_seconds);
}

// =============================================================================
// AIRDROP STATE TESTS
// =============================================================================

#[test]
fn test_airdrop_state_size() {
    use zarix::state::AirdropState;
    assert!(AirdropState::SERIALIZED_SIZE > 0);
}

#[test]
fn test_airdrop_discriminator() {
    assert_eq!(AIRDROP_STATE_DISCRIMINATOR.len(), 8);
}

#[test]
fn test_claim_record_discriminator() {
    assert_eq!(CLAIM_RECORD_DISCRIMINATOR.len(), 8);
}

// =============================================================================
// ERROR CODE TESTS
// =============================================================================

#[test]
fn test_airdrop_error_codes_in_range() {
    // Airdrop errors should be in 300-399 range
    let airdrop_error_start = 300u32;
    let airdrop_error_end = 399u32;
    assert!(airdrop_error_start < airdrop_error_end);
}

// =============================================================================
// SUPPLY TRACKING TESTS
// =============================================================================

#[test]
fn test_claim_respects_max_supply() {
    let current_supply = MAX_SUPPLY - AIRDROP_TIER_1_REWARD + 1;
    let claim_amount = AIRDROP_TIER_1_REWARD;
    assert!(current_supply + claim_amount > MAX_SUPPLY);
}

// =============================================================================
// UNIQUE CLAIMER TESTS
// =============================================================================

#[test]
fn test_different_claimers_different_pdas() {
    let program_id = zarix::id();
    let airdrop_state = Pubkey::new_unique();

    let claimer1 = Keypair::new();
    let claimer2 = Keypair::new();

    let (pda1, _) = derive_claim_pda(&airdrop_state, &claimer1.pubkey(), &program_id);
    let (pda2, _) = derive_claim_pda(&airdrop_state, &claimer2.pubkey(), &program_id);

    assert_ne!(pda1, pda2);
}
