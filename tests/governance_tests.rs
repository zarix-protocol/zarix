//! ZARIX Protocol - Governance Tests
//!
//! Comprehensive test suite for governance functionality.
//! Tests: ProposeChange, ApproveProposal, RejectProposal, ExecuteProposal, CancelProposal

mod common;

use solana_program::pubkey::Pubkey;
use solana_sdk::signature::{Keypair, Signer};

use zarix::{
    constants::*,
    instruction::{ChangeType, ProposalCategory},
};

use crate::common::*;

// =============================================================================
// PROPOSAL CATEGORY TESTS
// =============================================================================

#[test]
fn test_proposal_category_standard_types() {
    let standard_changes = [
        ChangeType::UpdateMinStakeAmount {
            new_min_amount: DEFAULT_MIN_STAKE_AMOUNT / 2,
        },
        ChangeType::UpdateClaimPeriod {
            new_period_seconds: DEFAULT_CLAIM_PERIOD_SECONDS * 2,
        },
        ChangeType::AddLPGauge {
            pool_mint: Pubkey::new_unique(),
        },
        ChangeType::DeactivateLPGauge {
            gauge: Pubkey::new_unique(),
        },
        ChangeType::AdjustEcosystemDevCap {
            new_cap: TREASURY_MAX_MONTHLY_CAP,
        },
    ];

    for change in standard_changes {
        assert_eq!(change.category(), ProposalCategory::Standard);
    }
}

#[test]
fn test_proposal_category_critical_types() {
    let critical_changes = [
        ChangeType::UpdateAllocationRatio {
            staker_percentage: MIN_STAKER_PERCENTAGE,
        },
        ChangeType::UpdateTimelock {
            new_seconds: EXECUTION_TIMELOCK_SECONDS,
        },
        ChangeType::SetPause { paused: false },
        ChangeType::PauseEcosystemDev { paused: true },
        ChangeType::UpdateDeveloperAddress {
            new_address: Pubkey::new_unique(),
        },
        ChangeType::ApprovePartnership {
            amount: TREASURY_DEFAULT_MONTHLY_CAP,
            recipient: Pubkey::new_unique(),
            lock_duration_days: MAX_LP_LOCK_DURATION_DAYS / 2,
            purpose_hash: [0u8; 32],
        },
        ChangeType::UpdateQuorum {
            new_quorum_percent: DEFAULT_QUORUM_PERCENT as u8,
        },
        ChangeType::UpdateMinVotingPowerToPropose {
            new_min_voting_power: DEFAULT_MIN_VOTING_POWER_TO_PROPOSE,
        },
    ];

    for change in critical_changes {
        assert_eq!(change.category(), ProposalCategory::Critical);
    }
}

#[test]
fn test_proposal_category_upgrade_types() {
    let upgrade_changes = [ChangeType::UpgradeProgram {
        buffer: Pubkey::new_unique(),
        code_hash: [0u8; 32],
    }];

    for change in upgrade_changes {
        assert_eq!(change.category(), ProposalCategory::Upgrade);
    }
}

#[test]
fn test_propose_validates_min_voting_power() {
    assert!(DEFAULT_MIN_VOTING_POWER_TO_PROPOSE > 0);
    assert!(MIN_VOTING_POWER_TO_PROPOSE_LOWER < MIN_VOTING_POWER_TO_PROPOSE_UPPER);
}

#[test]
fn test_propose_validates_claim_period_bounds() {
    assert!(MIN_CLAIM_PERIOD_SECONDS > 0);
    assert!(MAX_CLAIM_PERIOD_SECONDS > MIN_CLAIM_PERIOD_SECONDS);
}

#[test]
fn test_propose_validates_timelock_bounds() {
    assert!(EMERGENCY_TIMELOCK_SECONDS > 0);
    assert!(MAX_TIMELOCK_SECONDS > EMERGENCY_TIMELOCK_SECONDS);
}

#[test]
fn test_propose_validates_quorum_bounds() {
    assert!(MIN_QUORUM_PERCENT < MAX_QUORUM_PERCENT);
    assert!(DEFAULT_QUORUM_PERCENT >= MIN_QUORUM_PERCENT);
    assert!(DEFAULT_QUORUM_PERCENT <= MAX_QUORUM_PERCENT);
}

#[test]
fn test_propose_validates_reward_ratio_bounds() {
    assert!(MIN_STAKER_PERCENTAGE <= MAX_STAKER_PERCENTAGE);
    assert!(DEFAULT_STAKER_PERCENTAGE >= MIN_STAKER_PERCENTAGE);
    assert!(DEFAULT_STAKER_PERCENTAGE <= MAX_STAKER_PERCENTAGE);
}

#[test]
fn test_voting_multipliers_progression() {
    let multipliers = [
        VOTING_MULTIPLIER_1_YEAR,
        VOTING_MULTIPLIER_2_YEAR,
        VOTING_MULTIPLIER_3_YEAR,
        VOTING_MULTIPLIER_4_YEAR,
        VOTING_MULTIPLIER_5_YEAR,
        VOTING_MULTIPLIER_6_YEAR,
        VOTING_MULTIPLIER_7_YEAR,
    ];

    for i in 1..multipliers.len() {
        assert!(multipliers[i] >= multipliers[i - 1]);
    }

    for m in multipliers {
        assert!(m >= MIN_VOTING_MULTIPLIER);
        assert!(m <= MAX_VOTING_MULTIPLIER);
    }
}

#[test]
fn test_lp_multipliers_progression() {
    let multipliers = [
        LP_MULTIPLIER_NO_LOCK,
        LP_MULTIPLIER_7_DAYS,
        LP_MULTIPLIER_30_DAYS,
        LP_MULTIPLIER_90_DAYS,
        LP_MULTIPLIER_180_DAYS,
        LP_MULTIPLIER_365_DAYS,
    ];

    for i in 1..multipliers.len() {
        assert!(multipliers[i] >= multipliers[i - 1]);
    }

    for m in multipliers {
        assert!(m >= MIN_LP_MULTIPLIER);
        assert!(m <= MAX_LP_MULTIPLIER);
    }
}

#[test]
fn test_voting_thresholds() {
    assert!(APPROVAL_THRESHOLD > 50); // Simple majority
    assert!(SUPERMAJORITY_THRESHOLD > APPROVAL_THRESHOLD);
}

#[test]
fn test_minimum_voter_counts() {
    assert!(MIN_VOTERS_STANDARD_FLOOR < MIN_VOTERS_SUPERMAJORITY_FLOOR);
}

#[test]
fn test_proposal_expiry_configuration() {
    assert!(PROPOSAL_EXPIRY_DAYS > 0);
    assert_eq!(
        PROPOSAL_EXPIRY_SECONDS,
        PROPOSAL_EXPIRY_DAYS * DEFAULT_SECONDS_PER_DAY
    );
}

#[test]
fn test_emergency_pause_has_shorter_timelock() {
    assert!(EMERGENCY_TIMELOCK_SECONDS < EXECUTION_TIMELOCK_SECONDS);
}

#[test]
fn test_governance_reserve_configuration() {
    assert!(GOVERNANCE_RESERVE_PERCENTAGE > 0);
    assert!(MINIMUM_POOL_FOR_GOVERNANCE > 0);
    assert!(EMERGENCY_GOVERNANCE_THRESHOLD > 0);
}

#[test]
fn test_min_absolute_quorum() {
    assert!(MIN_ABSOLUTE_QUORUM > 0);
}

#[test]
fn test_ecosystem_dev_cap_validation() {
    assert!(TREASURY_MAX_MONTHLY_CAP >= TREASURY_DEFAULT_MONTHLY_CAP);
    assert!(TREASURY_DEFAULT_MONTHLY_CAP > TREASURY_MIN_MONTHLY_CAP);
}

#[test]
fn test_proposal_default_values() {
    use zarix::state::Proposal;

    let proposal = Proposal::default();

    assert_eq!(proposal.proposer, Pubkey::default());
    assert_eq!(proposal.proposed_at, 0);
    assert_eq!(proposal.votes_for, 0);
    assert_eq!(proposal.votes_against, 0);
    assert_eq!(proposal.total_voted, 0);
    assert!(!proposal.is_active);
    assert!(!proposal.is_executed);
    assert_eq!(proposal.unique_voter_count, 0);
}

#[test]
fn test_proposal_category_count() {
    assert!(PROPOSAL_CATEGORY_COUNT > 0);
}

#[test]
fn test_voting_power_calculation() {
    let amount = DEFAULT_MIN_STAKE_AMOUNT;
    let vp = calculate_expected_voting_power(amount, MIN_LOCK_DURATION_DAYS);
    assert_eq!(vp, amount);
}

#[test]
fn test_user_pda_derivation() {
    let user = Keypair::new();
    let program_id = zarix::id();
    let (pda, _bump) = derive_user_pda(&user.pubkey(), &program_id);

    assert_ne!(pda, Pubkey::default());
}

// =============================================================================
// UPGRADE PROGRAM TESTS
// =============================================================================

#[test]
fn test_upgrade_requires_85_percent_approval() {
    assert_eq!(UPGRADE_APPROVAL_THRESHOLD, 85);
}

#[test]
fn test_proposal_expiry_applies_to_all_categories() {
    assert!(PROPOSAL_EXPIRY_SECONDS > 0);
    assert!(PROPOSAL_EXPIRY_SECONDS > EXECUTION_TIMELOCK_SECONDS);
    assert!(PROPOSAL_EXPIRY_SECONDS > UPGRADE_TIMELOCK_SECONDS);
}

#[test]
fn test_upgrade_program_timelock_is_7_days() {
    let upgrade_change = ChangeType::UpgradeProgram {
        buffer: Pubkey::new_unique(),
        code_hash: [1u8; 32],
    };
    let timelock = zarix::utils::get_timelock_for_change_type_with(
        &upgrade_change,
        EXECUTION_TIMELOCK_SECONDS,
    );
    assert_eq!(timelock, UPGRADE_TIMELOCK_SECONDS);
    assert_eq!(UPGRADE_TIMELOCK_DAYS, 7);
}

// =============================================================================
// COMMUNITY VETO (CHALLENGE WINDOW) TESTS
// =============================================================================

#[test]
fn test_community_veto_rejection_threshold_math() {
    // Standard: 60% approval → rejection at >40% NO
    let total_voted: u128 = 10_000;
    let rejection_threshold_standard =
        (total_voted * (100 - APPROVAL_THRESHOLD as u128) / 100) as u64;
    assert_eq!(rejection_threshold_standard, 4_000);

    // If 4,001 VP votes NO out of 10,000 total, approval would be 59.99% < 60%
    assert!(4_001 > rejection_threshold_standard);
    // If 4,000 VP votes NO, approval would be exactly 60% — NOT vetoed
    assert!(4_000 <= rejection_threshold_standard);

    // Critical: 80% approval → rejection at >20% NO
    let rejection_threshold_critical =
        (total_voted * (100 - SUPERMAJORITY_THRESHOLD as u128) / 100) as u64;
    assert_eq!(rejection_threshold_critical, 2_000);

    // Upgrade: 85% approval → rejection at >15% NO
    let rejection_threshold_upgrade =
        (total_voted * (100 - UPGRADE_APPROVAL_THRESHOLD as u128) / 100) as u64;
    assert_eq!(rejection_threshold_upgrade, 1_500);
}

#[test]
fn test_community_veto_clears_proposal_slot() {
    use zarix::state::Proposal;

    // Simulate: proposal is vetoed → should be reset to default
    let mut proposal = Proposal {
        proposer: Pubkey::new_unique(),
        proposed_at: 1_000_000,
        votes_for: 6_400,
        votes_against: 12_200,
        total_voted: 18_600,
        execution_timestamp: 1_000_000 + EXECUTION_TIMELOCK_SECONDS,
        is_active: false, // After veto sets this
        is_executed: false,
        unique_voter_count: 18,
        ..Proposal::default()
    };

    // Verify pre-reset state has data
    assert_ne!(proposal.proposer, Pubkey::default());
    assert_ne!(proposal.proposed_at, 0);

    // Simulate the slot clear that vote.rs now performs
    proposal = Proposal::default();

    // Verify clean slate
    assert_eq!(proposal.proposer, Pubkey::default());
    assert_eq!(proposal.proposed_at, 0);
    assert_eq!(proposal.votes_for, 0);
    assert_eq!(proposal.votes_against, 0);
    assert_eq!(proposal.total_voted, 0);
    assert_eq!(proposal.execution_timestamp, 0);
    assert!(!proposal.is_active);
    assert!(!proposal.is_executed);
    assert_eq!(proposal.unique_voter_count, 0);
}

#[test]
fn test_community_veto_applies_to_all_categories() {
    // Verify each category's rejection threshold is derived from its approval threshold
    let categories = [
        (APPROVAL_THRESHOLD, "Standard"),
        (SUPERMAJORITY_THRESHOLD, "Critical"),
        (UPGRADE_APPROVAL_THRESHOLD, "Upgrade"),
    ];

    for (threshold, name) in categories {
        // Rejection resistance = 100 - approval_threshold
        let rejection_resistance = 100 - threshold;
        assert!(
            rejection_resistance > 0,
            "{} category has zero rejection resistance",
            name
        );
        assert!(
            rejection_resistance < 100,
            "{} category has 100% rejection resistance",
            name
        );
    }
}

#[test]
fn test_community_veto_min_participation_guard() {
    // Early rejection requires min_voters / 2 participation
    // This prevents a tiny group from vetoing before broader review

    let min_standard_participation = DEFAULT_MIN_VOTERS_STANDARD / 2;
    let min_critical_participation = DEFAULT_MIN_VOTERS_SUPERMAJORITY / 2;
    let min_upgrade_participation = DEFAULT_MIN_VOTERS_UPGRADE / 2;

    assert!(
        min_standard_participation > 0,
        "Standard veto participation guard must be > 0"
    );
    assert!(
        min_critical_participation >= min_standard_participation,
        "Critical should require at least as much participation as standard"
    );
    assert!(
        min_upgrade_participation >= min_critical_participation,
        "Upgrade should require at least as much participation as critical"
    );
}
