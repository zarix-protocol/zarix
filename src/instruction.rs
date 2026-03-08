//! ZARIX Protocol Instructions

use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::pubkey::Pubkey;

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, Copy, PartialEq, Default)]
#[borsh(use_discriminant = true)]
#[repr(u8)]
pub enum ProposalCategory {
    /// Standard: Protocol parameters, LP gauges (60% approval, 25 voters)
    #[default]
    Standard = 0,
    /// Critical: Infrastructure, economics, partnerships (80% approval, 100 voters)
    Critical = 1,
    /// Upgrade: Program code upgrades (85% approval, 150 voters, 7-day timelock)
    Upgrade = 2,
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq)]
pub enum ChangeType {
    UpdateMinStakeAmount {
        new_min_amount: u64,
    },
    UpdateClaimPeriod {
        new_period_seconds: i64,
    },
    UpdateTimelock {
        new_seconds: i64,
    },
    SetPause {
        paused: bool,
    },

    AddLPGauge {
        pool_mint: Pubkey,
    },
    DeactivateLPGauge {
        gauge: Pubkey,
    },
    UpdateAllocationRatio {
        staker_percentage: u8,
    },
    UpdateVotingMultipliers {
        multiplier_1_year: u64,
        multiplier_2_year: u64,
        multiplier_3_year: u64,
        multiplier_4_year: u64,
        multiplier_5_year: u64,
        multiplier_6_year: u64,
        multiplier_7_year: u64,
    },
    UpdateLPMultipliers {
        multiplier_no_lock: u64,
        multiplier_7_days: u64,
        multiplier_30_days: u64,
        multiplier_90_days: u64,
        multiplier_180_days: u64,
        multiplier_365_days: u64,
    },

    UpdateMinVotingPowerToPropose {
        new_min_voting_power: u64,
    },
    UpdateQuorum {
        new_quorum_percent: u8, // 10-51%
    },
    /// Update minimum voters (can only INCREASE from floor, max 10,000)
    UpdateMinVoters {
        new_min_voters_standard: u64,
        new_min_voters_supermajority: u64,
        new_min_voters_upgrade: u64,
    },

    AdjustEcosystemDevCap {
        new_cap: u64,
    },
    PauseEcosystemDev {
        paused: bool,
    },
    UpdateDeveloperAddress {
        new_address: Pubkey,
    },
    ApprovePartnership {
        amount: u64,
        recipient: Pubkey,
        lock_duration_days: u64,
        purpose_hash: [u8; 32],
    },

    UpgradeProgram {
        buffer: Pubkey,
        code_hash: [u8; 32],
    },
}

impl Default for ChangeType {
    fn default() -> Self {
        ChangeType::SetPause { paused: false }
    }
}

impl ChangeType {
    pub fn category(&self) -> ProposalCategory {
        match self {
            ChangeType::UpdateMinStakeAmount { .. }
            | ChangeType::UpdateClaimPeriod { .. }
            | ChangeType::AddLPGauge { .. }
            | ChangeType::DeactivateLPGauge { .. }
            | ChangeType::AdjustEcosystemDevCap { .. } => ProposalCategory::Standard,

            ChangeType::UpdateTimelock { .. }
            | ChangeType::UpdateQuorum { .. }
            | ChangeType::SetPause { .. }
            | ChangeType::UpdateAllocationRatio { .. }
            | ChangeType::UpdateVotingMultipliers { .. }
            | ChangeType::UpdateLPMultipliers { .. }
            | ChangeType::UpdateMinVotingPowerToPropose { .. }
            | ChangeType::UpdateMinVoters { .. }
            | ChangeType::PauseEcosystemDev { .. }
            | ChangeType::UpdateDeveloperAddress { .. }
            | ChangeType::ApprovePartnership { .. } => ProposalCategory::Critical,

            ChangeType::UpgradeProgram { .. } => ProposalCategory::Upgrade,
        }
    }
}

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub enum StakingInstruction {
    Initialize,

    Stake {
        amount: u64,
        lock_duration_days: u64,
    },

    ClaimReward {
        stake_index: u64,
    },

    Unstake {
        stake_index: u64,
    },

    PartialUnstake {
        stake_index: u64,
    },

    ExtendLock {
        stake_index: u64,
        new_lock_duration_days: u64,
    },

    InitializeLPGauge {
        pool_mint: Pubkey,
    },
    StakeLP {
        amount: u64,
        lock_duration_days: u64,
    },
    ClaimLPRewards {
        stake_index: u64,
    },
    UnstakeLP {
        stake_index: u64,
    },
    ExtendLPLock {
        stake_index: u64,
        new_lock_duration_days: u64,
    },

    ProposeChange {
        change_type: ChangeType,
    },
    ApproveProposal {
        category: ProposalCategory,
    },
    RejectProposal {
        category: ProposalCategory,
    },
    ExecuteProposal {
        category: ProposalCategory,
    },
    CancelProposal {
        category: ProposalCategory,
    },

    CreateTokenMetadata {
        name: String,
        symbol: String,
        uri: String,
    },

    InitializeTreasury {
        developer_address: Pubkey,
    },
    ClaimEcosystemDevFund {
        amount: u64,
    },
    ReleasePartnership {
        amount: u64,
        recipient: Pubkey,
        lock_duration_days: u64,
        purpose_hash: [u8; 32],
    },
    ClaimPartnershipUnlock {
        partnership_index: u64,
    },
    ApplyTreasuryChanges {
        change_type: ChangeType,
    },

    InitializeAirdrop {
        authority: Pubkey,
    },
    ClaimAirdrop {
        tier: u8,
        amount: u64,
        signature: [u8; 64],
        expiry_ts: i64,
    },
    ToggleAirdropActive {
        is_active: bool,
    },
    FinalizeAirdrop,
}
