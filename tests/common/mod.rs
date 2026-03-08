//! ZARIX Protocol Test Utilities
//!
//! Shared test helpers, fixtures, and utilities for comprehensive testing.
//! Follows international testing standards and best practices.
//!
//! Note: Some functions may appear unused but are available for future tests.

#![allow(dead_code)]

use solana_program::pubkey::Pubkey;

use zarix::{constants::*, instruction::StakingInstruction};

// =============================================================================
// PDA DERIVATION HELPERS
// =============================================================================

/// Derive user account PDA
pub fn derive_user_pda(user: &Pubkey, program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"user", user.as_ref()], program_id)
}

/// Derive stake PDA
pub fn derive_stake_pda(user: &Pubkey, stake_index: u64, program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"stake", user.as_ref(), &stake_index.to_le_bytes()],
        program_id,
    )
}

/// Derive LP gauge PDA
pub fn derive_lp_gauge_pda(pool_mint: &Pubkey, program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"lp_gauge", pool_mint.as_ref()], program_id)
}

/// Derive LP staker PDA
pub fn derive_lp_staker_pda(gauge: &Pubkey, user: &Pubkey, program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"lp_staker", gauge.as_ref(), user.as_ref()], program_id)
}

/// Derive LP stake PDA
pub fn derive_lp_stake_pda(
    gauge: &Pubkey,
    user: &Pubkey,
    stake_index: u64,
    program_id: &Pubkey,
) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[
            b"lp_stake",
            gauge.as_ref(),
            user.as_ref(),
            &stake_index.to_le_bytes(),
        ],
        program_id,
    )
}

/// Derive claim record PDA
pub fn derive_claim_pda(
    airdrop_state: &Pubkey,
    claimer: &Pubkey,
    program_id: &Pubkey,
) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"claim", airdrop_state.as_ref(), claimer.as_ref()],
        program_id,
    )
}

/// Derive partnership release PDA
pub fn derive_partnership_pda(partnership_index: u64, program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"partnership", &partnership_index.to_le_bytes()],
        program_id,
    )
}

// =============================================================================
// INSTRUCTION BUILDERS (using borsh serialization)
// =============================================================================

/// Build Initialize instruction data
pub fn build_initialize_ix() -> Vec<u8> {
    borsh::to_vec(&StakingInstruction::Initialize)
        .expect("Failed to serialize Initialize instruction")
}

/// Build Stake instruction data
pub fn build_stake_ix(amount: u64, lock_duration_days: u64) -> Vec<u8> {
    borsh::to_vec(&StakingInstruction::Stake {
        amount,
        lock_duration_days,
    })
    .expect("Failed to serialize Stake instruction")
}

/// Build ClaimReward instruction data
pub fn build_claim_reward_ix(stake_index: u64) -> Vec<u8> {
    borsh::to_vec(&StakingInstruction::ClaimReward { stake_index })
        .expect("Failed to serialize ClaimReward instruction")
}

/// Build Unstake instruction data
pub fn build_unstake_ix(stake_index: u64) -> Vec<u8> {
    borsh::to_vec(&StakingInstruction::Unstake { stake_index })
        .expect("Failed to serialize Unstake instruction")
}

/// Build ExtendLock instruction data
pub fn build_extend_lock_ix(stake_index: u64, new_lock_duration_days: u64) -> Vec<u8> {
    borsh::to_vec(&StakingInstruction::ExtendLock {
        stake_index,
        new_lock_duration_days,
    })
    .expect("Failed to serialize ExtendLock instruction")
}

/// Build PartialUnstake instruction data
pub fn build_partial_unstake_ix(stake_index: u64) -> Vec<u8> {
    borsh::to_vec(&StakingInstruction::PartialUnstake { stake_index })
        .expect("Failed to serialize PartialUnstake instruction")
}

/// Build InitializeAirdrop instruction data
pub fn build_initialize_airdrop_ix(authority: Pubkey) -> Vec<u8> {
    borsh::to_vec(&StakingInstruction::InitializeAirdrop { authority })
        .expect("Failed to serialize InitializeAirdrop instruction")
}

/// Build ClaimAirdrop instruction data
pub fn build_claim_airdrop_ix(
    tier: u8,
    amount: u64,
    signature: [u8; 64],
    expiry_ts: i64,
) -> Vec<u8> {
    borsh::to_vec(&StakingInstruction::ClaimAirdrop {
        tier,
        amount,
        signature,
        expiry_ts,
    })
    .expect("Failed to serialize ClaimAirdrop instruction")
}

/// Build InitializeTreasury instruction data
pub fn build_initialize_treasury_ix(developer_address: Pubkey) -> Vec<u8> {
    borsh::to_vec(&StakingInstruction::InitializeTreasury { developer_address })
        .expect("Failed to serialize InitializeTreasury instruction")
}

/// Build InitializeLPGauge instruction data
pub fn build_initialize_lp_gauge_ix(pool_mint: Pubkey) -> Vec<u8> {
    borsh::to_vec(&StakingInstruction::InitializeLPGauge { pool_mint })
        .expect("Failed to serialize InitializeLPGauge instruction")
}

/// Build StakeLP instruction data
pub fn build_stake_lp_ix(amount: u64, lock_duration_days: u64) -> Vec<u8> {
    borsh::to_vec(&StakingInstruction::StakeLP {
        amount,
        lock_duration_days,
    })
    .expect("Failed to serialize StakeLP instruction")
}

// =============================================================================
// CALCULATION HELPERS (for test assertions)
// =============================================================================

/// Calculate expected voting power for a stake
pub fn calculate_expected_voting_power(amount: u64, lock_duration_days: u64) -> u64 {
    let lock_years = lock_duration_days / MIN_LOCK_DURATION_DAYS;
    let multiplier = match lock_years {
        1 => VOTING_MULTIPLIER_1_YEAR,
        2 => VOTING_MULTIPLIER_2_YEAR,
        3 => VOTING_MULTIPLIER_3_YEAR,
        4 => VOTING_MULTIPLIER_4_YEAR,
        5 => VOTING_MULTIPLIER_5_YEAR,
        6 => VOTING_MULTIPLIER_6_YEAR,
        7.. => VOTING_MULTIPLIER_7_YEAR,
        _ => VOTING_MULTIPLIER_1_YEAR,
    };

    (amount as u128 * multiplier as u128 / 1000) as u64
}

/// Calculate expected LP multiplier
pub fn calculate_expected_lp_multiplier(lock_duration_days: u64) -> u64 {
    match lock_duration_days {
        0..=6 => LP_MULTIPLIER_NO_LOCK,
        7..=29 => LP_MULTIPLIER_7_DAYS,
        30..=89 => LP_MULTIPLIER_30_DAYS,
        90..=179 => LP_MULTIPLIER_90_DAYS,
        180..=364 => LP_MULTIPLIER_180_DAYS,
        _ => LP_MULTIPLIER_365_DAYS,
    }
}

/// Calculate epoch from timestamp
pub fn calculate_epoch(timestamp: i64, genesis: i64) -> u64 {
    if timestamp <= genesis {
        return 0;
    }
    ((timestamp - genesis) / EPOCH_DURATION_SECONDS) as u64
}

/// Get tier reward amount
pub fn get_tier_reward(tier: u8) -> u64 {
    match tier {
        1 => AIRDROP_TIER_1_REWARD,
        2 => AIRDROP_TIER_2_REWARD,
        3 => AIRDROP_TIER_3_REWARD,
        4 => AIRDROP_TIER_4_REWARD,
        _ => 0,
    }
}

// =============================================================================
// TIME HELPERS
// =============================================================================

/// Get seconds for N days
pub fn days_to_seconds(days: i64) -> i64 {
    days * DEFAULT_SECONDS_PER_DAY
}

/// Get seconds for N months
pub fn months_to_seconds(months: i64) -> i64 {
    months * DAYS_PER_MONTH * DEFAULT_SECONDS_PER_DAY
}

/// Get seconds for N years
pub fn years_to_seconds(years: i64) -> i64 {
    years * SECONDS_PER_YEAR
}
