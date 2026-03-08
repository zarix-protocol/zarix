//! ZARIX Protocol Constants

use solana_program::pubkey::Pubkey;

// =============================================================================
// NETWORK MODE CONFIGURATION
// =============================================================================

pub const TESTING_MODE: bool = false;

// =============================================================================
// TESTING MODE CONSTANTS (Devnet)
// =============================================================================
// Accelerated time and reduced thresholds for faster testing cycles.
// These values are ONLY used when TESTING_MODE = true
// =============================================================================

mod testing {
    pub const SECONDS_PER_MINUTE: i64 = 1;
    pub const SECONDS_PER_HOUR: i64 = 10 * SECONDS_PER_MINUTE; // 10 seconds
    pub const SECONDS_PER_DAY: i64 = 24 * SECONDS_PER_HOUR; // 240 seconds (~4 min)
    pub const SECONDS_PER_YEAR: i64 = 365 * SECONDS_PER_DAY; // ~2.4 days real time

    // Governance thresholds (reduced for testing)
    pub const MIN_VOTERS_STANDARD: u64 = 2; // Production: 25
    pub const MIN_VOTERS_SUPERMAJORITY: u64 = 3; // Production: 100
    pub const MIN_VOTERS_UPGRADE: u64 = 3; // Production: 150
}

// =============================================================================
//  PRODUCTION MODE CONSTANTS (Mainnet)
// =============================================================================
// Real time and full security thresholds for mainnet deployment.
// These values are ONLY used when TESTING_MODE = false
// =============================================================================

mod production {
    pub const SECONDS_PER_MINUTE: i64 = 60;
    pub const SECONDS_PER_HOUR: i64 = 60 * SECONDS_PER_MINUTE; // 3600 seconds
    pub const SECONDS_PER_DAY: i64 = 24 * SECONDS_PER_HOUR; // 86400 seconds
    pub const SECONDS_PER_YEAR: i64 = 365 * SECONDS_PER_DAY; // 31,536,000 seconds

    pub const MIN_VOTERS_STANDARD: u64 = 25;
    pub const MIN_VOTERS_SUPERMAJORITY: u64 = 100;
    pub const MIN_VOTERS_UPGRADE: u64 = 150;
}

// =============================================================================
// DERIVED CONSTANTS
// =============================================================================

pub const SECONDS_PER_MINUTE: i64 = if TESTING_MODE {
    testing::SECONDS_PER_MINUTE
} else {
    production::SECONDS_PER_MINUTE
};

pub const DEFAULT_SECONDS_PER_HOUR: i64 = if TESTING_MODE {
    testing::SECONDS_PER_HOUR
} else {
    production::SECONDS_PER_HOUR
};

pub const DEFAULT_SECONDS_PER_DAY: i64 = if TESTING_MODE {
    testing::SECONDS_PER_DAY
} else {
    production::SECONDS_PER_DAY
};

pub const SECONDS_PER_YEAR: i64 = if TESTING_MODE {
    testing::SECONDS_PER_YEAR
} else {
    production::SECONDS_PER_YEAR
};

pub const MIN_VOTERS_STANDARD_FLOOR: u64 = if TESTING_MODE {
    testing::MIN_VOTERS_STANDARD
} else {
    production::MIN_VOTERS_STANDARD
};

pub const MIN_VOTERS_SUPERMAJORITY_FLOOR: u64 = if TESTING_MODE {
    testing::MIN_VOTERS_SUPERMAJORITY
} else {
    production::MIN_VOTERS_SUPERMAJORITY
};

pub const MIN_VOTERS_UPGRADE_FLOOR: u64 = if TESTING_MODE {
    testing::MIN_VOTERS_UPGRADE
} else {
    production::MIN_VOTERS_UPGRADE
};

/// Default min voters (used at initialization, governance can INCREASE these)
pub const DEFAULT_MIN_VOTERS_STANDARD: u64 = MIN_VOTERS_STANDARD_FLOOR;
pub const DEFAULT_MIN_VOTERS_SUPERMAJORITY: u64 = MIN_VOTERS_SUPERMAJORITY_FLOOR;
pub const DEFAULT_MIN_VOTERS_UPGRADE: u64 = MIN_VOTERS_UPGRADE_FLOOR;

pub const MAX_MIN_VOTERS: u64 = 10_000;

// =============================================================================
// FIXED CONSTANTS
// =============================================================================
/// ZARIX Program ID - Main staking and governance program
pub const ZARIX_PROGRAM_ID: &str = "6uwVSD2u9FyZDPnyNPE8JeWyiwR2sy3ZexnVdfopXLVs";

/// Metaplex Token Metadata Program ID
pub const METAPLEX_TOKEN_METADATA_PROGRAM_ID: Pubkey =
    solana_program::pubkey!("metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s");

/// SPL Associated Token Account Program ID
pub const ASSOCIATED_TOKEN_PROGRAM_ID: Pubkey =
    solana_program::pubkey!("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");

/// BPF Upgradable Loader Program ID - Solana's official program upgrade mechanism
pub const BPF_UPGRADABLE_LOADER_ID: Pubkey =
    solana_program::pubkey!("BPFLoaderUpgradeab1e11111111111111111111111");

pub const DAYS_PER_MONTH: i64 = 30;

pub const MAX_REWARD_ACCRUAL_YEARS: i64 = 10;
pub const MAX_REWARD_ACCRUAL_PERIOD: i64 = MAX_REWARD_ACCRUAL_YEARS * SECONDS_PER_YEAR;

pub const GOVERNANCE_RESERVE_PERCENTAGE: u64 = 50_000;
pub const MINIMUM_POOL_FOR_GOVERNANCE: u64 = 3_750_000_000_000_000; // 3.75M ZARIX

pub const EMERGENCY_GOVERNANCE_THRESHOLD: u64 = 1_000_000_000_000_000; // 1M ZARIX

pub const INITIAL_SUPPLY: u64 = 0;

pub const MAX_SUPPLY: u64 = 150_000_000_000_000_000;

pub const BASIS_POINTS: u64 = 1_000_000;

pub const COMMUNITY_AIRDROP_ALLOCATION: u64 = 30_000_000_000_000_000;

pub const EXCHANGE_RESERVE: u64 = 10_000_000_000_000_000;

pub const ECOSYSTEM_DEV_FUND: u64 = 10_000_000_000_000_000;

pub const NETWORK_PARTICIPATION_POOL: u64 = 100_000_000_000_000_000;

pub const TOTAL_DAILY_ALLOCATION: u64 = 20_000_000_000_000;

/// Default staker reward percentage: 75%
pub const DEFAULT_STAKER_PERCENTAGE: u8 = 75;

pub const MIN_STAKER_PERCENTAGE: u8 = 50;
pub const MAX_STAKER_PERCENTAGE: u8 = 75;

/// Default daily allocations
pub const STAKER_DAILY_ALLOCATION: u64 = 15_000_000_000_000;
pub const LP_DAILY_ALLOCATION: u64 = 5_000_000_000_000;

/// Halving period: 730 days (2 years)
pub const HALVING_PERIOD_DAYS: i64 = 730;
pub const HALVING_PERIOD_SECONDS: i64 = HALVING_PERIOD_DAYS * DEFAULT_SECONDS_PER_DAY;

pub const HALVING_DIVISOR: u64 = 2;

/// Minimum daily rate: 2,500 ZARIX/day (after Phase D)
pub const MINIMUM_DAILY_RATE: u64 = 2_500_000_000_000;

pub const MIN_LOCK_DURATION_DAYS: u64 = 365;
pub const MAX_LOCK_DURATION_DAYS: u64 = 2555;

/// Multiplier bounds for voting power (basis points)
pub const MIN_VOTING_MULTIPLIER: u64 = 1000; // 1.0x minimum
pub const MAX_VOTING_MULTIPLIER: u64 = 10000; // 10.0x maximum

pub const VOTING_MULTIPLIER_1_YEAR: u64 = 1000; // 1.0x
pub const VOTING_MULTIPLIER_2_YEAR: u64 = 1500; // 1.5x
pub const VOTING_MULTIPLIER_3_YEAR: u64 = 2000; // 2.0x
pub const VOTING_MULTIPLIER_4_YEAR: u64 = 2500; // 2.5x
pub const VOTING_MULTIPLIER_5_YEAR: u64 = 3000; // 3.0x
pub const VOTING_MULTIPLIER_6_YEAR: u64 = 3500; // 3.5x
pub const VOTING_MULTIPLIER_7_YEAR: u64 = 4000; // 4.0x

pub const MAX_LP_LOCK_DURATION_DAYS: u64 = 365;

/// Multiplier bounds for LP lock (basis points)
pub const MIN_LP_MULTIPLIER: u64 = 1000; // 1.0x minimum
pub const MAX_LP_MULTIPLIER: u64 = 5000; // 5.0x maximum

pub const LP_MULTIPLIER_NO_LOCK: u64 = 1000; // 1.0x
pub const LP_MULTIPLIER_7_DAYS: u64 = 1050; // 1.05x
pub const LP_MULTIPLIER_30_DAYS: u64 = 1150; // 1.15x
pub const LP_MULTIPLIER_90_DAYS: u64 = 1500; // 1.5x
pub const LP_MULTIPLIER_180_DAYS: u64 = 1750; // 1.75x
pub const LP_MULTIPLIER_365_DAYS: u64 = 2000; // 2.0x

pub const DEFAULT_MIN_STAKE_AMOUNT: u64 = 10_000_000_000_000;

pub const MIN_STAKE_AMOUNT_LOWER: u64 = 1_000_000_000; // 1 ZARIX
pub const MIN_STAKE_AMOUNT_UPPER: u64 = 100_000_000_000_000; // 100,000 ZARIX

pub const MAX_STAKE_AMOUNT_PER_USER: u64 = 50_000_000_000_000_000;

pub const DEFAULT_CLAIM_PERIOD_DAYS: i64 = 1;
pub const MIN_CLAIM_PERIOD_DAYS: i64 = 1;
pub const MAX_CLAIM_PERIOD_DAYS: i64 = 30;

pub const DEFAULT_CLAIM_PERIOD_SECONDS: i64 = DEFAULT_CLAIM_PERIOD_DAYS * DEFAULT_SECONDS_PER_DAY;
pub const MIN_CLAIM_PERIOD_SECONDS: i64 = MIN_CLAIM_PERIOD_DAYS * DEFAULT_SECONDS_PER_DAY;
pub const MAX_CLAIM_PERIOD_SECONDS: i64 = MAX_CLAIM_PERIOD_DAYS * DEFAULT_SECONDS_PER_DAY;

pub const TREASURY_TOTAL_ALLOCATION: u64 = 20_000_000_000_000_000;

pub const TREASURY_ECOSYSTEM_DEV_BUDGET: u64 = 10_000_000_000_000_000;

pub const TREASURY_PARTNERSHIP_BUDGET: u64 = 10_000_000_000_000_000;

pub const TREASURY_DEFAULT_MONTHLY_CAP: u64 = 83_333_000_000_000;
pub const TREASURY_MIN_MONTHLY_CAP: u64 = 0;
pub const TREASURY_MAX_MONTHLY_CAP: u64 = 100_000_000_000_000;

pub const TREASURY_CLAIM_INTERVAL_DAYS: i64 = 30;
pub const TREASURY_CLAIM_INTERVAL_SECONDS: i64 =
    TREASURY_CLAIM_INTERVAL_DAYS * DEFAULT_SECONDS_PER_DAY;

pub const ECOSYSTEM_DEV_RELEASE_DURATION_MONTHS: u64 = 120;

pub const ECOSYSTEM_DEV_MONTHLY_RELEASE: u64 = 83_333_000_000_000;

pub const PARTIAL_UNSTAKE_MIN_LOCK_YEARS: u64 = 3;

pub const PARTIAL_UNSTAKE_WAIT_MONTHS: u64 = 12;

pub const PARTIAL_UNSTAKE_INTERVAL_DAYS: i64 = 30;

pub const EPOCH_DURATION_SECONDS: i64 = DEFAULT_SECONDS_PER_DAY;

/// Epoch duration (1 day)
pub const EPOCH_SNAPSHOT_COUNT: usize = 45;

pub const MAX_EPOCHS_PER_CLAIM: u64 = 30;

pub const DEFAULT_QUORUM_PERCENT: u64 = 34;
pub const MIN_QUORUM_PERCENT: u64 = 10;
pub const MAX_QUORUM_PERCENT: u64 = 51;

pub const MIN_ABSOLUTE_QUORUM: u64 = 100_000_000_000_000;

pub const MIN_NETWORK_STAKED_FOR_GOVERNANCE: u64 = 500_000_000_000_000;

pub const DEFAULT_MIN_VOTING_POWER_TO_PROPOSE: u64 = 500_000_000_000_000;
pub const MIN_VOTING_POWER_TO_PROPOSE_LOWER: u64 = 100_000_000_000_000;
pub const MIN_VOTING_POWER_TO_PROPOSE_UPPER: u64 = 1_000_000_000_000_000;

pub const PROPOSAL_CATEGORY_COUNT: usize = 3;

/// Approval thresholds (percentage of votes_for required)
pub const APPROVAL_THRESHOLD: u64 = 60; // Standard proposals
pub const SUPERMAJORITY_THRESHOLD: u64 = 80; // Critical proposals
pub const UPGRADE_APPROVAL_THRESHOLD: u64 = 85; // Program upgrades

pub const PROPOSAL_EXPIRY_DAYS: i64 = 14;
pub const PROPOSAL_EXPIRY_SECONDS: i64 = PROPOSAL_EXPIRY_DAYS * DEFAULT_SECONDS_PER_DAY;

pub const EXECUTION_TIMELOCK_HOURS: i64 = 48;
pub const EMERGENCY_TIMELOCK_HOURS: i64 = 24;
pub const MAX_TIMELOCK_DAYS: i64 = 7;
pub const UPGRADE_TIMELOCK_DAYS: i64 = 7;

pub const EXECUTION_TIMELOCK_SECONDS: i64 = EXECUTION_TIMELOCK_HOURS * DEFAULT_SECONDS_PER_HOUR;
pub const EMERGENCY_TIMELOCK_SECONDS: i64 = EMERGENCY_TIMELOCK_HOURS * DEFAULT_SECONDS_PER_HOUR;
pub const MAX_TIMELOCK_SECONDS: i64 = MAX_TIMELOCK_DAYS * DEFAULT_SECONDS_PER_DAY;
pub const UPGRADE_TIMELOCK_SECONDS: i64 = UPGRADE_TIMELOCK_DAYS * DEFAULT_SECONDS_PER_DAY;

// -----------------------------------------------------------------------------
// ACCOUNT DISCRIMINATORS (8-byte unique identifiers)
// -----------------------------------------------------------------------------

pub const PROGRAM_STATE_DISCRIMINATOR: [u8; 8] = [0x5A, 0x41, 0x52, 0x49, 0x58, 0x53, 0x54, 0x41]; // "ZARIXSTA"
pub const USER_ACCOUNT_DISCRIMINATOR: [u8; 8] = [0x5A, 0x41, 0x52, 0x49, 0x58, 0x55, 0x53, 0x52]; // "ZARIXUSR"
pub const STAKE_PDA_DISCRIMINATOR: [u8; 8] = [0x5A, 0x41, 0x52, 0x49, 0x58, 0x53, 0x54, 0x4B]; // "ZARIXSTK"
pub const LP_GAUGE_DISCRIMINATOR: [u8; 8] = [0x5A, 0x41, 0x52, 0x49, 0x58, 0x4C, 0x50, 0x47]; // "ZARIXLPG"
pub const LP_STAKER_DISCRIMINATOR: [u8; 8] = [0x5A, 0x41, 0x52, 0x49, 0x58, 0x4C, 0x50, 0x41]; // "ZARIXLPA"
pub const LP_STAKE_PDA_DISCRIMINATOR: [u8; 8] = [0x5A, 0x41, 0x52, 0x49, 0x58, 0x4C, 0x50, 0x4B]; // "ZARIXLPK"
pub const TREASURY_STATE_DISCRIMINATOR: [u8; 8] = [0x5A, 0x41, 0x52, 0x49, 0x58, 0x54, 0x52, 0x59]; // "ZARIXTRY"
pub const PARTNERSHIP_RELEASE_DISCRIMINATOR: [u8; 8] =
    [0x5A, 0x41, 0x52, 0x49, 0x58, 0x50, 0x54, 0x52]; // "ZARIXPTR"
pub const AIRDROP_STATE_DISCRIMINATOR: [u8; 8] = [0x5A, 0x41, 0x52, 0x49, 0x58, 0x41, 0x49, 0x52]; // "ZARIXAIR"
pub const CLAIM_RECORD_DISCRIMINATOR: [u8; 8] = [0x5A, 0x41, 0x52, 0x49, 0x58, 0x43, 0x4C, 0x4D]; // "ZARIXCLM"
pub const PENDING_UPGRADE_DISCRIMINATOR: [u8; 8] = [0x5A, 0x41, 0x52, 0x49, 0x58, 0x55, 0x50, 0x47]; // "ZARIXUPG"

pub const AIRDROP_TOTAL_ALLOCATION: u64 = 30_000_000_000_000_000;

pub const AIRDROP_CLAIM_WINDOW_DAYS: i64 = 90;
pub const AIRDROP_CLAIM_WINDOW_SECONDS: i64 = AIRDROP_CLAIM_WINDOW_DAYS * DEFAULT_SECONDS_PER_DAY;

// Tier rewards (in ZARIX tokens with 9 decimals)
pub const AIRDROP_TIER_1_REWARD: u64 = 10_000_000_000_000; // 10,000 ZARIX
pub const AIRDROP_TIER_2_REWARD: u64 = 25_000_000_000_000; // 25,000 ZARIX
pub const AIRDROP_TIER_3_REWARD: u64 = 50_000_000_000_000; // 50,000 ZARIX
pub const AIRDROP_TIER_4_REWARD: u64 = 100_000_000_000_000; // 100,000 ZARIX

// Ed25519 signature verification error codes
pub const AIRDROP_ERR_MISSING_ED25519_IX: u32 = 311;
pub const AIRDROP_ERR_INVALID_SIGNATURE: u32 = 312;
pub const AIRDROP_ERR_NOT_DEPLOYER: u32 = 313;
pub const AIRDROP_ERR_SIGNATURE_EXPIRED: u32 = 314;

// SOL balance thresholds (in lamports, 1 SOL = 1_000_000_000)
pub const AIRDROP_TIER_1_MIN_SOL: u64 = 10_000_000; // 0.01 SOL
pub const AIRDROP_TIER_2_MIN_SOL: u64 = 250_000_000; // 0.25 SOL
pub const AIRDROP_TIER_3_MIN_SOL: u64 = 500_000_000; // 0.50 SOL
pub const AIRDROP_TIER_4_MIN_SOL: u64 = 1_000_000_000; // 1.00 SOL

// =============================================================================
// COMPILE-TIME ASSERTIONS
// =============================================================================

const _: () = assert!(
    AIRDROP_TOTAL_ALLOCATION == COMMUNITY_AIRDROP_ALLOCATION,
    "Airdrop allocation must equal Community Airdrop allocation (30M)"
);

const _: () = assert!(
    COMMUNITY_AIRDROP_ALLOCATION == 30_000_000_000_000_000,
    "Community Airdrop must equal 30M"
);

const _: () = assert!(
    COMMUNITY_AIRDROP_ALLOCATION
        + EXCHANGE_RESERVE
        + ECOSYSTEM_DEV_FUND
        + NETWORK_PARTICIPATION_POOL
        == MAX_SUPPLY,
    "All allocations must sum to MAX_SUPPLY (150M)"
);

const _: () = assert!(
    TREASURY_ECOSYSTEM_DEV_BUDGET + TREASURY_PARTNERSHIP_BUDGET == TREASURY_TOTAL_ALLOCATION,
    "Treasury budgets must sum to TREASURY_TOTAL_ALLOCATION (20M)"
);

const _: () = assert!(
    TREASURY_DEFAULT_MONTHLY_CAP <= TREASURY_MAX_MONTHLY_CAP,
    "Default monthly cap must not exceed maximum"
);

const _: () = assert!(
    TREASURY_TOTAL_ALLOCATION == EXCHANGE_RESERVE + ECOSYSTEM_DEV_FUND,
    "Treasury total must equal Partnership Reserve + Ecosystem Development Fund"
);

const _: () = assert!(
    AIRDROP_TIER_1_REWARD < AIRDROP_TIER_2_REWARD,
    "Tier 1 reward must be less than Tier 2"
);

const _: () = assert!(
    AIRDROP_TIER_2_REWARD < AIRDROP_TIER_3_REWARD,
    "Tier 2 reward must be less than Tier 3"
);

const _: () = assert!(
    AIRDROP_TIER_3_REWARD < AIRDROP_TIER_4_REWARD,
    "Tier 3 reward must be less than Tier 4"
);
