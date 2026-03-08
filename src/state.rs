//! ZARIX Protocol State Definitions

use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::pubkey::Pubkey;

use crate::constants::EPOCH_SNAPSHOT_COUNT;
use crate::instruction::ChangeType;

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct ProgramState {
    pub discriminator: [u8; 8],
    pub deployer: Pubkey,
    pub token_mint: Pubkey,
    pub min_stake_amount: u64,
    pub total_supply: u64,
    pub total_network_staked: u64,
    pub staker_reward_pool_balance: u64,
    pub lp_reward_pool_balance: u64,
    pub ecosystem_dev_fund_balance: u64,
    pub is_initialized: bool,
    pub is_paused: bool,
    pub genesis_timestamp: i64,
    pub last_distribution_timestamp: i64,
    pub claim_period_seconds: i64,
    pub current_halving_phase: u8,
    pub staker_reward_percentage: u8,
    pub timelock_seconds: i64,
    pub quorum_percent: u8,

    pub min_voters_standard: u64,
    pub min_voters_supermajority: u64,
    pub min_voters_upgrade: u64,

    pub has_standard_proposal: bool,
    pub standard_proposal: Proposal,
    pub has_critical_proposal: bool,
    pub critical_proposal: Proposal,
    pub has_upgrade_proposal: bool,
    pub upgrade_proposal: Proposal,
    pub min_voting_power_to_propose: u64,

    pub pending_upgrade_buffer: Pubkey,
    pub pending_upgrade_code_hash: [u8; 32],

    pub pending_network_stake: u64,
    pub epoch_snapshots: [u64; EPOCH_SNAPSHOT_COUNT],
    pub current_snapshot_index: u8,
    pub last_epoch_processed: u64,

    pub voting_multiplier_1_year: u64,
    pub voting_multiplier_2_year: u64,
    pub voting_multiplier_3_year: u64,
    pub voting_multiplier_4_year: u64,
    pub voting_multiplier_5_year: u64,
    pub voting_multiplier_6_year: u64,
    pub voting_multiplier_7_year: u64,
    pub lp_multiplier_no_lock: u64,
    pub lp_multiplier_7_days: u64,
    pub lp_multiplier_30_days: u64,
    pub lp_multiplier_90_days: u64,
    pub lp_multiplier_180_days: u64,
    pub lp_multiplier_365_days: u64,

    pub authorized_gauge_count: u8,
    pub authorized_gauges: [Pubkey; 10],

    pub last_applied_standard_nonce: i64,
    pub last_applied_critical_nonce: i64,
    pub last_applied_upgrade_nonce: i64,

    pub global_total_weighted_lp: u128,

    pub _reserved: [u8; 240],
}

impl ProgramState {
    pub const SERIALIZED_SIZE: usize = 2048;
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct UserAccount {
    pub discriminator: [u8; 8],
    pub owner: Pubkey,
    pub is_activated: bool,
    pub next_stake_index: u64,
    pub active_stake_count: u64,
    pub total_earned_rewards: u64,
    pub voting_power: u64,
    pub first_stake_timestamp: i64,
    pub last_voted_standard_proposal: i64,
    pub last_voted_critical_proposal: i64,
    pub last_voted_upgrade_proposal: i64,
    pub total_staked_amount: u64,
    pub voting_power_snapshot: u64,
    pub snapshot_set_at: i64,
    pub _reserved: [u8; 48],
}

impl UserAccount {
    /// Serialized size: 8 + 32 + 1 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 48 = 177 bytes
    /// Allocate 192 bytes for alignment
    pub const SERIALIZED_SIZE: usize = 192;
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct StakePDA {
    pub discriminator: [u8; 8],
    pub owner: Pubkey,
    pub stake_index: u64,
    pub amount: u64,
    pub start_timestamp: i64,
    pub lock_duration_days: u64,
    pub lock_end_timestamp: i64,
    pub last_claim_timestamp: i64,
    pub total_withdrawn: u64,
    pub voting_power_multiplier: u64,
    pub last_partial_unstake_timestamp: i64,
    pub is_closed: bool,
    pub is_pending: bool,
    pub activation_epoch: u64,
    pub accumulated_rewards: u64,
    pub last_reward_epoch: u64,
    pub total_claimed_rewards: u64,
    pub _reserved: [u8; 64],
}

impl StakePDA {
    /// Serialized size: 8 + 32 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 1 + 1 + 8 + 8 + 8 + 8 + 64 = 218 bytes
    /// Allocate 224 bytes for alignment
    pub const SERIALIZED_SIZE: usize = 224;
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct LPGaugeState {
    pub discriminator: [u8; 8],
    pub pool_mint: Pubkey,
    pub total_lp_staked: u64,
    pub total_weighted_lp: u128,
    pub daily_allocation: u64,
    pub last_distribution_timestamp: i64,
    pub is_active: bool,
    pub _reserved: [u8; 47],
}

impl LPGaugeState {
    /// Serialized size: 8 + 32 + 8 + 16 + 8 + 8 + 1 + 47 = 128 bytes
    pub const SERIALIZED_SIZE: usize = 128;
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct LPStakerAccount {
    pub discriminator: [u8; 8],
    pub owner: Pubkey,
    pub gauge: Pubkey,
    pub next_stake_index: u64,
    pub active_stake_count: u64,
    pub total_lp_staked: u64,
    pub total_earned_rewards: u64,
    pub _reserved: [u8; 56],
}

impl LPStakerAccount {
    /// Serialized size: 8 + 32 + 32 + 8 + 8 + 8 + 8 + 56 = 160 bytes
    pub const SERIALIZED_SIZE: usize = 160;
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct LPStakePDA {
    pub discriminator: [u8; 8],
    pub owner: Pubkey,
    pub gauge: Pubkey,
    pub stake_index: u64,
    pub lp_amount: u64,
    pub lock_duration_days: u64,
    pub lock_end_timestamp: i64,
    pub lock_multiplier: u64,
    pub stake_timestamp: i64,
    pub last_claim_timestamp: i64,
    pub total_earned_rewards: u64,
    pub is_closed: bool,
    pub accumulated_rewards: u64,
    pub _reserved: [u8; 47],
}

impl LPStakePDA {
    /// Serialized size: 8 + 32 + 32 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 1 + 55 = 192 bytes
    pub const SERIALIZED_SIZE: usize = 192;
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, Default)]
pub struct Proposal {
    pub change_type: ChangeType,
    pub proposer: Pubkey,
    pub proposed_at: i64,
    pub votes_for: u64,
    pub votes_against: u64,
    pub total_voted: u64,
    pub execution_timestamp: i64,
    pub is_active: bool,
    pub is_executed: bool,
    pub unique_voter_count: u64,
    pub snapshot_total_staked: u64,
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct TreasuryState {
    pub discriminator: [u8; 8],
    pub program_id: Pubkey,
    pub token_mint: Pubkey,
    pub is_initialized: bool,

    pub ecosystem_dev_total_budget: u64,
    pub ecosystem_dev_total_claimed: u64,
    pub ecosystem_dev_monthly_cap: u64,
    pub ecosystem_dev_min_cap: u64,
    pub ecosystem_dev_max_cap: u64,
    pub developer_address: Pubkey,
    pub last_ecosystem_dev_claim_timestamp: i64,
    pub ecosystem_dev_months_claimed: u64,
    pub ecosystem_dev_paused: bool,

    pub partnership_total_budget: u64,
    pub partnership_total_released: u64,
    pub partnership_count: u64,

    pub genesis_timestamp: i64,
    pub _reserved: [u8; 64],
}

impl TreasuryState {
    /// Serialized size: 8 + 32 + 32 + 1 + 8 + 8 + 8 + 8 + 8 + 32 + 8 + 8 + 1 + 8 + 8 + 8 + 8 + 64 = 258 bytes
    /// Allocate 320 bytes for alignment (Treasury is critical, needs more headroom)
    pub const SERIALIZED_SIZE: usize = 320;
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct PartnershipRelease {
    pub discriminator: [u8; 8],
    pub partnership_index: u64,
    pub recipient: Pubkey,
    pub amount: u64,
    pub lock_duration_days: u64,
    pub lock_end_timestamp: i64,
    pub amount_unlocked: u64,
    pub release_timestamp: i64,
    pub purpose_hash: [u8; 32],
    pub is_fully_unlocked: bool,
    pub _reserved: [u8; 63],
}

impl PartnershipRelease {
    /// Serialized size: 8 + 8 + 32 + 8 + 8 + 8 + 8 + 8 + 32 + 1 + 63 = 184 bytes
    /// Allocate 192 bytes for alignment
    pub const SERIALIZED_SIZE: usize = 192;
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct AirdropState {
    pub discriminator: [u8; 8],
    pub is_initialized: bool,
    pub is_active: bool,
    pub is_finalized: bool,
    pub authority: Pubkey,
    pub token_mint: Pubkey,
    pub total_allocation: u64,
    pub total_claimed: u64,
    pub total_claimants: u64,
    pub total_burned: u64,
    pub start_timestamp: i64,
    pub end_timestamp: i64,
    pub created_at: i64,
    pub finalized_at: i64,
    pub _reserved: [u8; 53],
}

impl AirdropState {
    /// Serialized size: 8 + 1 + 1 + 1 + 32 + 32 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 53 = 192 bytes
    pub const SERIALIZED_SIZE: usize = 192;
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct ClaimRecord {
    pub discriminator: [u8; 8],
    pub claimer: Pubkey,
    pub tier: u8,
    pub amount: u64,
    pub claimed_at: i64,
    pub _reserved: [u8; 39],
}

impl ClaimRecord {
    /// Serialized size: 8 + 32 + 1 + 8 + 8 + 39 = 96 bytes
    pub const SERIALIZED_SIZE: usize = 96;
}
