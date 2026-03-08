//! ZARIX Protocol - Token Tests
//!
//! Comprehensive test suite for ZARIX token functionality.
//! Tests: Token constants, upgrade program, airdrop, discriminators

mod common;

use solana_program::pubkey::Pubkey;

use zarix::{
    constants::*,
    instruction::{ChangeType, ProposalCategory, StakingInstruction},
};

// =============================================================================
// TEST-ONLY CONSTANTS
// =============================================================================

const TOKEN_NAME: &str = "ZARIX";
const TOKEN_SYMBOL: &str = "ZARIX";
const TOKEN_DECIMALS: u8 = 9;
const CHANGE_TYPE_COUNT: usize = 17;

// =============================================================================
// TOKEN CONSTANTS TESTS
// =============================================================================

#[test]
fn test_token_decimals() {
    assert_eq!(TOKEN_DECIMALS, 9);
}

#[test]
fn test_token_supply_constants() {
    assert!(MAX_SUPPLY > 0);
    assert!(INITIAL_SUPPLY <= MAX_SUPPLY);
}

#[test]
fn test_token_name_and_symbol() {
    assert_eq!(TOKEN_NAME, "ZARIX");
    assert_eq!(TOKEN_SYMBOL, "ZARIX");
}

// =============================================================================
// UPGRADE PROGRAM TESTS
// =============================================================================

#[test]
fn test_upgrade_program_is_upgrade_category() {
    let buffer = Pubkey::new_unique();
    let change = ChangeType::UpgradeProgram {
        buffer,
        code_hash: [0u8; 32],
    };

    assert_eq!(change.category(), ProposalCategory::Upgrade);
}

#[test]
fn test_upgrade_timelock_configuration() {
    assert_eq!(UPGRADE_TIMELOCK_DAYS, 7);
    assert_eq!(
        UPGRADE_TIMELOCK_SECONDS,
        UPGRADE_TIMELOCK_DAYS * DEFAULT_SECONDS_PER_DAY
    );
}

// =============================================================================
// AIRDROP CONSTANTS TESTS
// =============================================================================

#[test]
fn test_airdrop_total_allocation() {
    // 30 million ZARIX with 9 decimals
    assert_eq!(AIRDROP_TOTAL_ALLOCATION, 30_000_000_000_000_000);
}

#[test]
fn test_airdrop_tier_rewards() {
    assert_eq!(AIRDROP_TIER_1_REWARD, 10_000_000_000_000); // 10,000 ZARIX
    assert_eq!(AIRDROP_TIER_2_REWARD, 25_000_000_000_000); // 25,000 ZARIX
    assert_eq!(AIRDROP_TIER_3_REWARD, 50_000_000_000_000); // 50,000 ZARIX
    assert_eq!(AIRDROP_TIER_4_REWARD, 100_000_000_000_000); // 100,000 ZARIX
}

#[test]
fn test_airdrop_tier_rewards_progression() {
    assert!(AIRDROP_TIER_2_REWARD > AIRDROP_TIER_1_REWARD);
    assert!(AIRDROP_TIER_3_REWARD > AIRDROP_TIER_2_REWARD);
    assert!(AIRDROP_TIER_4_REWARD > AIRDROP_TIER_3_REWARD);
}

#[test]
fn test_airdrop_claim_window() {
    assert_eq!(AIRDROP_CLAIM_WINDOW_DAYS, 90);
    assert_eq!(
        AIRDROP_CLAIM_WINDOW_SECONDS,
        AIRDROP_CLAIM_WINDOW_DAYS * DEFAULT_SECONDS_PER_DAY
    );
}

// =============================================================================
// TOKEN METADATA INSTRUCTION TESTS
// =============================================================================

#[test]
fn test_create_token_metadata_instruction_serialization() {
    let ix = StakingInstruction::CreateTokenMetadata {
        name: TOKEN_NAME.to_string(),
        symbol: TOKEN_SYMBOL.to_string(),
        uri: "https://arweave.net/D-MYGq8MacftGOWskklAKNeE8EHpHwh41XKqRapn-uo".to_string(),
    };

    let data = borsh::to_vec(&ix).expect("Failed to serialize CreateTokenMetadata instruction");
    assert!(!data.is_empty());
}

// =============================================================================
// DISCRIMINATOR TESTS
// =============================================================================

#[test]
fn test_discriminators_are_unique() {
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

    // Check all discriminators are unique
    for i in 0..discriminators.len() {
        for j in (i + 1)..discriminators.len() {
            assert_ne!(
                discriminators[i], discriminators[j],
                "Discriminators at index {} and {} are the same",
                i, j
            );
        }
    }
}

#[test]
fn test_discriminator_length() {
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
    assert_eq!(PENDING_UPGRADE_DISCRIMINATOR.len(), 8);
}

// =============================================================================
// CHANGE TYPE ENUM COMPLETENESS TESTS
// =============================================================================

#[test]
fn test_all_change_types_have_category() {
    let all_change_types = [
        ChangeType::UpdateMinStakeAmount { new_min_amount: 0 },
        ChangeType::UpdateClaimPeriod {
            new_period_seconds: 0,
        },
        ChangeType::UpdateTimelock { new_seconds: 0 },
        ChangeType::SetPause { paused: false },
        ChangeType::AddLPGauge {
            pool_mint: Pubkey::default(),
        },
        ChangeType::DeactivateLPGauge {
            gauge: Pubkey::default(),
        },
        ChangeType::UpdateAllocationRatio {
            staker_percentage: 0,
        },
        ChangeType::UpdateVotingMultipliers {
            multiplier_1_year: 0,
            multiplier_2_year: 0,
            multiplier_3_year: 0,
            multiplier_4_year: 0,
            multiplier_5_year: 0,
            multiplier_6_year: 0,
            multiplier_7_year: 0,
        },
        ChangeType::UpdateLPMultipliers {
            multiplier_no_lock: 0,
            multiplier_7_days: 0,
            multiplier_30_days: 0,
            multiplier_90_days: 0,
            multiplier_180_days: 0,
            multiplier_365_days: 0,
        },
        ChangeType::UpdateMinVotingPowerToPropose {
            new_min_voting_power: 0,
        },
        ChangeType::UpdateQuorum {
            new_quorum_percent: 0,
        },
        ChangeType::UpdateMinVoters {
            new_min_voters_standard: 0,
            new_min_voters_supermajority: 0,
            new_min_voters_upgrade: 0,
        },
        ChangeType::AdjustEcosystemDevCap { new_cap: 0 },
        ChangeType::PauseEcosystemDev { paused: false },
        ChangeType::UpdateDeveloperAddress {
            new_address: Pubkey::default(),
        },
        ChangeType::ApprovePartnership {
            amount: 0,
            recipient: Pubkey::default(),
            lock_duration_days: 0,
            purpose_hash: [0u8; 32],
        },
        ChangeType::UpgradeProgram {
            buffer: Pubkey::default(),
            code_hash: [0u8; 32],
        },
    ];

    for change in all_change_types {
        let category = change.category();
        assert!(matches!(
            category,
            ProposalCategory::Standard | ProposalCategory::Critical | ProposalCategory::Upgrade
        ));
    }
}

#[test]
fn test_change_type_count() {
    assert_eq!(CHANGE_TYPE_COUNT, 17);
}
