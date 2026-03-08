//! ZARIX Protocol Utility Functions

use borsh::BorshDeserialize;
use solana_program::{
    account_info::AccountInfo,
    entrypoint::ProgramResult,
    msg,
    program::{invoke, invoke_signed},
    program_error::ProgramError,
    program_pack::Pack,
    pubkey::Pubkey,
    sysvar::{clock::Clock, SysvarId},
};
use solana_system_interface::instruction as system_instruction;
use solana_system_interface::program as system_program;

use crate::constants::*;
use crate::instruction::{ChangeType, ProposalCategory};
use crate::state::*;

/// Debug logging macro - only logs when TESTING_MODE is true
#[macro_export]
macro_rules! log_msg {
    ($($arg:tt)*) => {
        if $crate::constants::TESTING_MODE {
            solana_program::msg!($($arg)*)
        }
    };
}

/// Always log - for critical messages in production
#[macro_export]
macro_rules! log_always {
    ($($arg:tt)*) => { solana_program::msg!($($arg)*) };
}

// =============================================================================
// ACCOUNT VALIDATION
// =============================================================================

#[inline]
pub fn system_program_id() -> Pubkey {
    system_program::ID
}

#[inline]
pub fn require_signer(account: &AccountInfo) -> ProgramResult {
    if !account.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }
    Ok(())
}

#[inline]
pub fn require_program_owner(
    account: &AccountInfo,
    program_id: &Pubkey,
    name: &str,
) -> ProgramResult {
    if account.owner != program_id {
        msg!("{} not owned by this program", name);
        return Err(ProgramError::IncorrectProgramId);
    }
    Ok(())
}

#[inline]
pub fn require_token_program(token_program: &AccountInfo) -> ProgramResult {
    if token_program.key != &spl_token::id() {
        msg!("Invalid token program");
        return Err(ProgramError::IncorrectProgramId);
    }
    Ok(())
}

#[inline]
pub fn require_clock_sysvar(clock_info: &AccountInfo) -> ProgramResult {
    if clock_info.key != &Clock::id() {
        msg!("Invalid clock sysvar");
        return Err(ProgramError::InvalidAccountData);
    }
    Ok(())
}

#[inline]
pub fn require_system_program(sys_program: &AccountInfo) -> ProgramResult {
    if sys_program.key != &system_program_id() {
        msg!("Invalid system program");
        return Err(ProgramError::IncorrectProgramId);
    }
    Ok(())
}

// =============================================================================
// STATE LOADING
// =============================================================================

/// Validate that account is the correct ProgramState PDA
#[inline]
pub fn require_program_state_pda(account: &AccountInfo, program_id: &Pubkey) -> ProgramResult {
    let (expected_pda, _) = Pubkey::find_program_address(&[b"state"], program_id);
    if account.key != &expected_pda {
        msg!(
            "Invalid program state PDA: expected {}, got {}",
            expected_pda,
            account.key
        );
        return Err(ProgramError::InvalidAccountData);
    }
    Ok(())
}

#[inline(never)]
pub fn load_program_state_checked(
    account: &AccountInfo,
    program_id: &Pubkey,
) -> Result<Box<ProgramState>, ProgramError> {
    require_program_state_pda(account, program_id)?;

    let data_ref = account.data.borrow();
    if data_ref.len() < std::mem::size_of::<ProgramState>() {
        msg!(
            "Program state data too small: {} < {}",
            data_ref.len(),
            std::mem::size_of::<ProgramState>()
        );
        return Err(ProgramError::InvalidAccountData);
    }
    let mut data_slice = &data_ref[..];
    let state = Box::new(
        ProgramState::deserialize(&mut data_slice).map_err(|_| ProgramError::InvalidAccountData)?,
    );
    if state.discriminator != PROGRAM_STATE_DISCRIMINATOR {
        msg!("Invalid program state discriminator");
        return Err(ProgramError::InvalidAccountData);
    }
    Ok(state)
}

/// Load ProgramState to heap (avoids stack overflow - struct is ~2KB)
/// WARNING: This does NOT validate PDA - use load_program_state_checked for security
#[inline(never)]
pub(crate) fn load_program_state(account: &AccountInfo) -> Result<Box<ProgramState>, ProgramError> {
    let data_ref = account.data.borrow();
    if data_ref.len() < std::mem::size_of::<ProgramState>() {
        msg!(
            "Program state data too small: {} < {}",
            data_ref.len(),
            std::mem::size_of::<ProgramState>()
        );
        return Err(ProgramError::InvalidAccountData);
    }
    let mut data_slice = &data_ref[..];
    let state = Box::new(
        ProgramState::deserialize(&mut data_slice).map_err(|_| ProgramError::InvalidAccountData)?,
    );
    if state.discriminator != PROGRAM_STATE_DISCRIMINATOR {
        msg!("Invalid program state discriminator");
        return Err(ProgramError::InvalidAccountData);
    }
    Ok(state)
}

/// Lightweight struct for reading essential fields only
pub struct ProgramStateMinimal {
    pub deployer: Pubkey,
    pub token_mint: Pubkey,
}

/// Load only deployer and token_mint (avoids full deserialization)
#[inline(never)]
pub fn load_program_state_minimal(
    account: &AccountInfo,
) -> Result<ProgramStateMinimal, ProgramError> {
    let data_ref = account.data.borrow();

    if data_ref.len() < 72 {
        msg!("Program state data too small for minimal read");
        return Err(ProgramError::InvalidAccountData);
    }

    if data_ref[0..8] != PROGRAM_STATE_DISCRIMINATOR {
        msg!("Invalid program state discriminator");
        return Err(ProgramError::InvalidAccountData);
    }

    let deployer =
        Pubkey::try_from(&data_ref[8..40]).map_err(|_| ProgramError::InvalidAccountData)?;
    let token_mint =
        Pubkey::try_from(&data_ref[40..72]).map_err(|_| ProgramError::InvalidAccountData)?;

    Ok(ProgramStateMinimal {
        deployer,
        token_mint,
    })
}

/// Extended minimal struct with LP gauge authorization
pub struct ProgramStateForGauge {
    pub deployer: Pubkey,
    pub token_mint: Pubkey,
    pub is_gauge_authorized: bool,
}

#[inline(never)]
pub fn check_gauge_authorization(
    account: &AccountInfo,
    pool_mint: &Pubkey,
    program_id: &Pubkey,
) -> Result<ProgramStateForGauge, ProgramError> {
    require_program_state_pda(account, program_id)?;

    let data_ref = account.data.borrow();

    if data_ref.len() < 72 {
        msg!("Program state data too small");
        return Err(ProgramError::InvalidAccountData);
    }

    if data_ref[0..8] != PROGRAM_STATE_DISCRIMINATOR {
        msg!("Invalid program state discriminator");
        return Err(ProgramError::InvalidAccountData);
    }

    let deployer =
        Pubkey::try_from(&data_ref[8..40]).map_err(|_| ProgramError::InvalidAccountData)?;
    let token_mint =
        Pubkey::try_from(&data_ref[40..72]).map_err(|_| ProgramError::InvalidAccountData)?;

    drop(data_ref);
    let state = load_program_state(account)?;

    let mut is_gauge_authorized = false;
    for i in 0..state.authorized_gauge_count as usize {
        if state.authorized_gauges[i] == *pool_mint {
            is_gauge_authorized = true;
            break;
        }
    }

    Ok(ProgramStateForGauge {
        deployer,
        token_mint,
        is_gauge_authorized,
    })
}

/// Core validation struct
pub struct ProgramStateCore {
    pub deployer: Pubkey,
    pub token_mint: Pubkey,
    pub is_paused: bool,
    pub is_initialized: bool,
    pub genesis_timestamp: i64,
    pub min_stake_amount: u64,
    pub staker_reward_pool_balance: u64,
}

// Borsh serialization offsets for ProgramState (sequential, no padding):
// discriminator: [u8;8] = 0..8, deployer: Pubkey = 8..40, token_mint: Pubkey = 40..72,
// min_stake_amount: u64 = 72..80, total_supply: u64 = 80..88,
// total_network_staked: u64 = 88..96, staker_reward_pool_balance: u64 = 96..104,
// lp_reward_pool_balance: u64 = 104..112, ecosystem_dev_fund_balance: u64 = 112..120,
// is_initialized: bool = 120, is_paused: bool = 121, genesis_timestamp: i64 = 122..130
const BORSH_OFF_DISCRIMINATOR: usize = 0;
const BORSH_OFF_DEPLOYER: usize = 8;
const BORSH_OFF_TOKEN_MINT: usize = 40;
const BORSH_OFF_MIN_STAKE: usize = 72;
const BORSH_OFF_STAKER_POOL: usize = 96;
const BORSH_OFF_IS_INITIALIZED: usize = 120;
const BORSH_OFF_IS_PAUSED: usize = 121;
const BORSH_OFF_GENESIS_TS: usize = 122;

/// Load core fields for basic validation (~100 bytes vs ~2KB full state)
#[inline(never)]
pub fn load_program_state_core(account: &AccountInfo) -> Result<ProgramStateCore, ProgramError> {
    let data_ref = account.data.borrow();

    if data_ref.len() < 200 {
        msg!("Program state data too small for core read");
        return Err(ProgramError::InvalidAccountData);
    }

    if data_ref[BORSH_OFF_DISCRIMINATOR..BORSH_OFF_DISCRIMINATOR + 8] != PROGRAM_STATE_DISCRIMINATOR
    {
        msg!("Invalid program state discriminator");
        return Err(ProgramError::InvalidAccountData);
    }

    let deployer = Pubkey::try_from(&data_ref[BORSH_OFF_DEPLOYER..BORSH_OFF_DEPLOYER + 32])
        .map_err(|_| ProgramError::InvalidAccountData)?;
    let token_mint = Pubkey::try_from(&data_ref[BORSH_OFF_TOKEN_MINT..BORSH_OFF_TOKEN_MINT + 32])
        .map_err(|_| ProgramError::InvalidAccountData)?;

    let min_stake_amount = u64::from_le_bytes(
        data_ref[BORSH_OFF_MIN_STAKE..BORSH_OFF_MIN_STAKE + 8]
            .try_into()
            .map_err(|_| ProgramError::InvalidAccountData)?,
    );

    let staker_reward_pool_balance = u64::from_le_bytes(
        data_ref[BORSH_OFF_STAKER_POOL..BORSH_OFF_STAKER_POOL + 8]
            .try_into()
            .map_err(|_| ProgramError::InvalidAccountData)?,
    );

    let is_initialized = data_ref[BORSH_OFF_IS_INITIALIZED] != 0;
    let is_paused = data_ref[BORSH_OFF_IS_PAUSED] != 0;

    let genesis_timestamp = i64::from_le_bytes(
        data_ref[BORSH_OFF_GENESIS_TS..BORSH_OFF_GENESIS_TS + 8]
            .try_into()
            .map_err(|_| ProgramError::InvalidAccountData)?,
    );

    Ok(ProgramStateCore {
        deployer,
        token_mint,
        is_paused,
        is_initialized,
        genesis_timestamp,
        min_stake_amount,
        staker_reward_pool_balance,
    })
}

#[inline]
pub fn load_user_account(account: &AccountInfo) -> Result<UserAccount, ProgramError> {
    let data_ref = account.data.borrow();
    if data_ref.len() < std::mem::size_of::<UserAccount>() {
        msg!(
            "User account data too small: {} < {}",
            data_ref.len(),
            std::mem::size_of::<UserAccount>()
        );
        return Err(ProgramError::InvalidAccountData);
    }
    let mut data_slice = &data_ref[..];
    let user_account =
        UserAccount::deserialize(&mut data_slice).map_err(|_| ProgramError::InvalidAccountData)?;
    if user_account.discriminator != USER_ACCOUNT_DISCRIMINATOR {
        msg!("Invalid user account discriminator");
        return Err(ProgramError::InvalidAccountData);
    }
    Ok(user_account)
}

/// Load StakePDA from account data
#[inline]
pub fn load_stake_pda(account: &AccountInfo) -> Result<StakePDA, ProgramError> {
    let data_ref = account.data.borrow();

    if data_ref.len() < 8 || data_ref[0..8] != STAKE_PDA_DISCRIMINATOR {
        msg!("Invalid stake PDA discriminator");
        return Err(ProgramError::InvalidAccountData);
    }

    let mut data_slice = &data_ref[..];
    StakePDA::deserialize(&mut data_slice).map_err(|_| {
        msg!("Failed to deserialize StakePDA");
        ProgramError::InvalidAccountData
    })
}

// =============================================================================
// PDA DERIVATION
// =============================================================================

pub fn derive_stake_pda(user: &Pubkey, stake_index: u64, program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"stake", user.as_ref(), &stake_index.to_le_bytes()],
        program_id,
    )
}

// =============================================================================
// SAFE PDA ACCOUNT CREATION
// =============================================================================

/// Create a PDA account safely, handling pre-funded accounts.
/// Prevents griefing attacks where an attacker sends lamports to a PDA
/// address before initialization, causing `create_account` to fail with
/// `AccountAlreadyInUse`.
///
/// If the account already has lamports (pre-funded), uses
/// `transfer` (top-up) + `allocate` + `assign` instead of `create_account`.
pub fn create_pda_account_safe<'a>(
    payer: &AccountInfo<'a>,
    pda_account: &AccountInfo<'a>,
    system_program_info: &AccountInfo<'a>,
    space: u64,
    rent_lamports: u64,
    owner: &Pubkey,
    signer_seeds: &[&[u8]],
) -> ProgramResult {
    if pda_account.data_len() > 0 {
        msg!("PDA account already has data allocated");
        return Err(ProgramError::AccountAlreadyInitialized);
    }

    let current_lamports = pda_account.lamports();
    if current_lamports > 0 {
        if current_lamports < rent_lamports {
            let top_up = rent_lamports - current_lamports;
            invoke(
                &system_instruction::transfer(payer.key, pda_account.key, top_up),
                &[
                    payer.clone(),
                    pda_account.clone(),
                    system_program_info.clone(),
                ],
            )?;
        }

        invoke_signed(
            &system_instruction::allocate(pda_account.key, space),
            &[pda_account.clone()],
            &[signer_seeds],
        )?;

        invoke_signed(
            &system_instruction::assign(pda_account.key, owner),
            &[pda_account.clone()],
            &[signer_seeds],
        )?;
    } else {
        invoke_signed(
            &system_instruction::create_account(
                payer.key,
                pda_account.key,
                rent_lamports,
                space,
                owner,
            ),
            &[
                payer.clone(),
                pda_account.clone(),
                system_program_info.clone(),
            ],
            &[signer_seeds],
        )?;
    }

    Ok(())
}

// =============================================================================
// TOKEN ACCOUNT HELPERS
// =============================================================================

#[inline]
pub fn unpack_token_account_checked(
    account: &AccountInfo,
    name: &str,
) -> Result<spl_token::state::Account, ProgramError> {
    let data = account.try_borrow_data()?;
    if data.len() < spl_token::state::Account::LEN {
        msg!("Invalid {} token account", name);
        return Err(ProgramError::InvalidAccountData);
    }
    spl_token::state::Account::unpack(&data)
}

#[inline]
pub fn validate_token_account(
    account: &AccountInfo,
    expected_owner: &Pubkey,
    expected_mint: &Pubkey,
    name: &str,
) -> Result<spl_token::state::Account, ProgramError> {
    let token_acc = unpack_token_account_checked(account, name)?;
    if token_acc.owner != *expected_owner {
        msg!("{} token account owner mismatch", name);
        return Err(ProgramError::InvalidAccountData);
    }
    if token_acc.mint != *expected_mint {
        msg!("{} token account mint mismatch", name);
        return Err(ProgramError::InvalidAccountData);
    }
    Ok(token_acc)
}

// =============================================================================
// CLOCK HELPERS
// =============================================================================

pub fn deserialize_clock(data: &[u8]) -> Result<Clock, ProgramError> {
    if data.len() < 40 {
        return Err(ProgramError::InvalidAccountData);
    }
    Ok(Clock {
        slot: u64::from_le_bytes([
            data[0], data[1], data[2], data[3], data[4], data[5], data[6], data[7],
        ]),
        epoch_start_timestamp: i64::from_le_bytes([
            data[8], data[9], data[10], data[11], data[12], data[13], data[14], data[15],
        ]),
        epoch: u64::from_le_bytes([
            data[16], data[17], data[18], data[19], data[20], data[21], data[22], data[23],
        ]),
        leader_schedule_epoch: u64::from_le_bytes([
            data[24], data[25], data[26], data[27], data[28], data[29], data[30], data[31],
        ]),
        unix_timestamp: i64::from_le_bytes([
            data[32], data[33], data[34], data[35], data[36], data[37], data[38], data[39],
        ]),
    })
}

// =============================================================================
// MULTIPLIER CALCULATIONS
// =============================================================================

pub fn calculate_voting_multiplier(lock_duration_days: u64) -> u64 {
    let lock_years = lock_duration_days / 365;
    match lock_years {
        1 => VOTING_MULTIPLIER_1_YEAR,
        2 => VOTING_MULTIPLIER_2_YEAR,
        3 => VOTING_MULTIPLIER_3_YEAR,
        4 => VOTING_MULTIPLIER_4_YEAR,
        5 => VOTING_MULTIPLIER_5_YEAR,
        6 => VOTING_MULTIPLIER_6_YEAR,
        7.. => VOTING_MULTIPLIER_7_YEAR,
        _ => VOTING_MULTIPLIER_1_YEAR,
    }
}

pub fn calculate_voting_multiplier_from_state(
    lock_duration_days: u64,
    state: &ProgramState,
) -> u64 {
    let lock_years = lock_duration_days / 365;
    match lock_years {
        1 => state.voting_multiplier_1_year,
        2 => state.voting_multiplier_2_year,
        3 => state.voting_multiplier_3_year,
        4 => state.voting_multiplier_4_year,
        5 => state.voting_multiplier_5_year,
        6 => state.voting_multiplier_6_year,
        7.. => state.voting_multiplier_7_year,
        _ => state.voting_multiplier_1_year,
    }
}

pub fn calculate_lp_multiplier(lock_duration_days: u64) -> u64 {
    match lock_duration_days {
        0 => LP_MULTIPLIER_NO_LOCK,
        1..=6 => LP_MULTIPLIER_NO_LOCK,
        7..=29 => LP_MULTIPLIER_7_DAYS,
        30..=89 => LP_MULTIPLIER_30_DAYS,
        90..=179 => LP_MULTIPLIER_90_DAYS,
        180..=364 => LP_MULTIPLIER_180_DAYS,
        365.. => LP_MULTIPLIER_365_DAYS,
    }
}

pub fn calculate_lp_multiplier_from_state(lock_duration_days: u64, state: &ProgramState) -> u64 {
    match lock_duration_days {
        0 => state.lp_multiplier_no_lock,
        1..=6 => state.lp_multiplier_no_lock,
        7..=29 => state.lp_multiplier_7_days,
        30..=89 => state.lp_multiplier_30_days,
        90..=179 => state.lp_multiplier_90_days,
        180..=364 => state.lp_multiplier_180_days,
        365.. => state.lp_multiplier_365_days,
    }
}

// =============================================================================
// HALVING CALCULATIONS
// =============================================================================

pub fn calculate_halving_phase(genesis_timestamp: i64, current_timestamp: i64) -> u8 {
    let elapsed = current_timestamp - genesis_timestamp;
    let halving_count = elapsed / HALVING_PERIOD_SECONDS;
    if halving_count >= 4 {
        4
    } else {
        halving_count as u8
    }
}

#[inline]
pub fn calculate_halving_phase_for_epoch(epoch: u64) -> u8 {
    let halving_count = epoch / (HALVING_PERIOD_DAYS as u64);
    if halving_count >= 4 {
        4
    } else {
        halving_count as u8
    }
}

pub fn get_phase_daily_allocation(phase: u8) -> u64 {
    match phase {
        0 => TOTAL_DAILY_ALLOCATION,
        1 => TOTAL_DAILY_ALLOCATION / HALVING_DIVISOR,
        2 => TOTAL_DAILY_ALLOCATION / (HALVING_DIVISOR * HALVING_DIVISOR),
        3 => TOTAL_DAILY_ALLOCATION / (HALVING_DIVISOR * HALVING_DIVISOR * HALVING_DIVISOR),
        _ => MINIMUM_DAILY_RATE,
    }
}

pub fn get_staker_allocation_from_ratio(staker_percentage: u8, phase: u8) -> u64 {
    let phase_total = get_phase_daily_allocation(phase);
    (phase_total * (staker_percentage as u64)) / 100
}

pub fn get_lp_allocation_from_ratio(staker_percentage: u8, phase: u8) -> u64 {
    let phase_total = get_phase_daily_allocation(phase);
    let staker_allocation = get_staker_allocation_from_ratio(staker_percentage, phase);
    phase_total.saturating_sub(staker_allocation)
}

pub fn get_current_staker_allocation(phase: u8) -> u64 {
    get_staker_allocation_from_ratio(DEFAULT_STAKER_PERCENTAGE, phase)
}

pub fn get_current_lp_allocation(phase: u8) -> u64 {
    get_lp_allocation_from_ratio(DEFAULT_STAKER_PERCENTAGE, phase)
}

// =============================================================================
// REWARD CALCULATIONS
// =============================================================================

pub fn calculate_staker_daily_reward(
    user_stake: u64,
    total_network_stake: u64,
    daily_allocation: u64,
) -> Result<u64, ProgramError> {
    if total_network_stake == 0 {
        return Ok(0);
    }

    let reward_u128 = (user_stake as u128)
        .checked_mul(daily_allocation as u128)
        .and_then(|v| v.checked_div(total_network_stake as u128))
        .ok_or(ProgramError::InvalidAccountData)?;

    u64::try_from(reward_u128).map_err(|_| ProgramError::InvalidAccountData)
}

pub fn calculate_lp_daily_reward(
    user_lp_amount: u64,
    user_multiplier: u64,
    total_weighted_lp: u128,
    daily_allocation: u64,
) -> Result<u64, ProgramError> {
    if total_weighted_lp == 0 {
        return Ok(0);
    }

    let user_weighted = (user_lp_amount as u128)
        .checked_mul(user_multiplier as u128)
        .and_then(|v| v.checked_div(1000))
        .ok_or(ProgramError::InvalidAccountData)?;

    let reward_u128 = user_weighted
        .checked_mul(daily_allocation as u128)
        .and_then(|v| v.checked_div(total_weighted_lp))
        .ok_or(ProgramError::InvalidAccountData)?;

    u64::try_from(reward_u128).map_err(|_| ProgramError::InvalidAccountData)
}

// =============================================================================
// GOVERNANCE HELPERS
// =============================================================================

pub fn get_user_voting_power(user_account: &UserAccount) -> u64 {
    if user_account.active_stake_count == 0 {
        return 0;
    }
    user_account.voting_power
}

pub fn calculate_quorum_threshold(total_network_staked: u64, quorum_percent: u8) -> u64 {
    let percentage_quorum = total_network_staked
        .checked_mul(quorum_percent as u64)
        .unwrap_or(0)
        / 100;

    // Enforce minimum absolute quorum (prevents low-stake attacks)
    percentage_quorum.max(MIN_ABSOLUTE_QUORUM)
}

pub fn has_quorum(proposal: &Proposal, total_network_staked: u64, quorum_percent: u8) -> bool {
    let quorum_threshold = calculate_quorum_threshold(total_network_staked, quorum_percent);
    proposal.total_voted >= quorum_threshold
}

pub fn is_approved(proposal: &Proposal) -> bool {
    if proposal.total_voted == 0 {
        return false;
    }
    let approval_threshold = proposal
        .total_voted
        .checked_mul(APPROVAL_THRESHOLD)
        .unwrap_or(0)
        / 100;
    proposal.votes_for >= approval_threshold
}

pub fn has_supermajority(proposal: &Proposal) -> bool {
    if proposal.total_voted == 0 {
        return false;
    }
    let threshold = proposal
        .total_voted
        .checked_mul(SUPERMAJORITY_THRESHOLD)
        .unwrap_or(0)
        / 100;
    proposal.votes_for >= threshold
}

/// Check if proposal has upgrade supermajority (85%)
pub fn has_upgrade_supermajority(proposal: &Proposal) -> bool {
    if proposal.total_voted == 0 {
        return false;
    }
    let threshold = proposal
        .total_voted
        .checked_mul(UPGRADE_APPROVAL_THRESHOLD)
        .unwrap_or(0)
        / 100;
    proposal.votes_for >= threshold
}

pub fn get_timelock_for_change_type_with(change_type: &ChangeType, timelock_seconds: i64) -> i64 {
    match change_type {
        ChangeType::SetPause { paused } => {
            if *paused {
                0
            } else {
                EMERGENCY_TIMELOCK_SECONDS
            }
        }
        ChangeType::UpgradeProgram { .. } => UPGRADE_TIMELOCK_SECONDS,
        _ => timelock_seconds,
    }
}

pub fn is_proposal_fully_approved(
    proposal: &Proposal,
    category: ProposalCategory,
    total_network_staked: u64,
    quorum_percent: u8,
    min_voters_standard: u64,
    min_voters_supermajority: u64,
    min_voters_upgrade: u64,
) -> bool {
    if !has_quorum(proposal, total_network_staked, quorum_percent) {
        return false;
    }

    match category {
        ProposalCategory::Standard => {
            is_approved(proposal) && proposal.unique_voter_count >= min_voters_standard
        }
        ProposalCategory::Critical => {
            has_supermajority(proposal) && proposal.unique_voter_count >= min_voters_supermajority
        }
        ProposalCategory::Upgrade => {
            has_upgrade_supermajority(proposal) && proposal.unique_voter_count >= min_voters_upgrade
        }
    }
}

// =============================================================================
// EPOCH SYSTEM
// =============================================================================

#[inline]
pub fn calculate_current_epoch(current_timestamp: i64, genesis_timestamp: i64) -> u64 {
    if current_timestamp <= genesis_timestamp {
        return 0;
    }
    let elapsed = current_timestamp - genesis_timestamp;
    (elapsed / EPOCH_DURATION_SECONDS) as u64
}

#[inline]
pub fn get_snapshot_index(epoch: u64) -> usize {
    (epoch as usize) % EPOCH_SNAPSHOT_COUNT
}

/// Process epoch transition and update halving phase
pub fn process_epoch_transition_if_needed(
    state: &mut ProgramState,
    current_timestamp: i64,
) -> bool {
    let current_epoch = calculate_current_epoch(current_timestamp, state.genesis_timestamp);

    // Update halving phase
    let current_phase = calculate_halving_phase_for_epoch(current_epoch);
    if current_phase != state.current_halving_phase {
        log_msg!(
            "Halving phase updated: {} -> {} (epoch {})",
            state.current_halving_phase,
            current_phase,
            current_epoch
        );
        state.current_halving_phase = current_phase;
    }

    // Handle invalid last_epoch_processed
    const MAX_REASONABLE_EPOCH: u64 = 100_000;
    if state.last_epoch_processed > MAX_REASONABLE_EPOCH
        && state.last_epoch_processed > current_epoch
    {
        solana_program::msg!(
            "Detected invalid last_epoch_processed: {}, resetting",
            state.last_epoch_processed
        );
        state.total_network_staked = state
            .total_network_staked
            .saturating_add(state.pending_network_stake);
        state.pending_network_stake = 0;
        state.last_epoch_processed = current_epoch;
        for i in 0..EPOCH_SNAPSHOT_COUNT {
            state.epoch_snapshots[i] = state.total_network_staked;
        }
        state.current_snapshot_index = get_snapshot_index(current_epoch) as u8;
        return true;
    }

    if current_epoch <= state.last_epoch_processed {
        return false;
    }

    let epochs_behind = current_epoch - state.last_epoch_processed;

    // Skip ahead if too far behind
    if epochs_behind > EPOCH_SNAPSHOT_COUNT as u64 {
        solana_program::msg!("Epoch catch-up: {} epochs behind, skipping", epochs_behind);
        state.total_network_staked = state
            .total_network_staked
            .saturating_add(state.pending_network_stake);
        state.pending_network_stake = 0;
        for i in 0..EPOCH_SNAPSHOT_COUNT {
            state.epoch_snapshots[i] = state.total_network_staked;
        }
        state.current_snapshot_index = get_snapshot_index(current_epoch) as u8;
        state.last_epoch_processed = current_epoch;
        return true;
    }

    // Process each missed epoch: activate pending stakes BEFORE snapshot
    for epoch in (state.last_epoch_processed + 1)..=current_epoch {
        let snapshot_index = get_snapshot_index(epoch);
        state.total_network_staked = state
            .total_network_staked
            .saturating_add(state.pending_network_stake);
        state.pending_network_stake = 0;
        state.epoch_snapshots[snapshot_index] = state.total_network_staked;
        state.current_snapshot_index = snapshot_index as u8;
    }

    state.last_epoch_processed = current_epoch;
    true
}

pub fn get_epoch_snapshot(state: &ProgramState, epoch: u64, current_epoch: u64) -> u64 {
    let effective_total = state
        .total_network_staked
        .saturating_add(state.pending_network_stake);

    if epoch >= current_epoch {
        return effective_total;
    }

    if current_epoch.saturating_sub(epoch) >= EPOCH_SNAPSHOT_COUNT as u64 {
        let oldest_index =
            get_snapshot_index(current_epoch.saturating_sub(EPOCH_SNAPSHOT_COUNT as u64 - 1));
        let snapshot = state.epoch_snapshots[oldest_index];
        return if snapshot == 0 {
            effective_total
        } else {
            snapshot
        };
    }

    let snapshot_index = get_snapshot_index(epoch);
    let snapshot = state.epoch_snapshots[snapshot_index];
    if snapshot == 0 {
        effective_total
    } else {
        snapshot
    }
}

/// Result of epoch rewards calculation
pub struct EpochRewardsResult {
    pub rewards: u64,
    pub last_processed_epoch: u64,
    pub fully_processed: bool,
}

/// Calculate accumulated rewards across epochs
pub fn calculate_epoch_rewards(
    stake: &StakePDA,
    state: &ProgramState,
    current_epoch: u64,
) -> EpochRewardsResult {
    log_msg!(
        "[REWARD_CALC] current_epoch={}, activation_epoch={}, last_reward_epoch={}, is_pending={}",
        current_epoch,
        stake.activation_epoch,
        stake.last_reward_epoch,
        stake.is_pending
    );

    if stake.is_pending {
        log_msg!("[REWARD_CALC] Stake is pending, returning 0 rewards");
        return EpochRewardsResult {
            rewards: 0,
            last_processed_epoch: stake.last_reward_epoch,
            fully_processed: true,
        };
    }

    let remaining_stake = stake.amount.saturating_sub(stake.total_withdrawn);
    if remaining_stake == 0 {
        log_msg!("[REWARD_CALC] No remaining stake, returning 0 rewards");
        return EpochRewardsResult {
            rewards: 0,
            last_processed_epoch: stake.last_reward_epoch,
            fully_processed: true,
        };
    }

    let start_epoch = stake
        .last_reward_epoch
        .saturating_add(1)
        .max(stake.activation_epoch);

    // Calculate accrual cutoff epoch (lock_end + 10 years)
    // Rewards stop accruing after this epoch
    let accrual_cutoff_seconds = stake
        .lock_end_timestamp
        .saturating_add(MAX_REWARD_ACCRUAL_PERIOD);
    let accrual_cutoff_epoch = if accrual_cutoff_seconds > state.genesis_timestamp {
        ((accrual_cutoff_seconds - state.genesis_timestamp) / EPOCH_DURATION_SECONDS) as u64
    } else {
        0
    };

    // Limit ideal_end_epoch to accrual cutoff (cannot earn past 10 years after lock end)
    let ideal_end_epoch = current_epoch.saturating_sub(1).min(accrual_cutoff_epoch);

    log_msg!(
        "[REWARD_CALC] start_epoch={}, ideal_end_epoch={}, remaining_stake={}",
        start_epoch,
        ideal_end_epoch,
        remaining_stake
    );

    if start_epoch > ideal_end_epoch {
        log_msg!("[REWARD_CALC] start_epoch > ideal_end_epoch, returning 0 rewards");
        return EpochRewardsResult {
            rewards: 0,
            last_processed_epoch: stake.last_reward_epoch,
            fully_processed: true,
        };
    }

    let epochs_to_process = ideal_end_epoch
        .saturating_sub(start_epoch)
        .saturating_add(1);
    let (actual_end_epoch, fully_processed) = if epochs_to_process > MAX_EPOCHS_PER_CLAIM {
        (
            start_epoch
                .saturating_add(MAX_EPOCHS_PER_CLAIM)
                .saturating_sub(1),
            false,
        )
    } else {
        (ideal_end_epoch, true)
    };

    log_msg!(
        "[REWARD_CALC] epochs_to_process={}, actual_end_epoch={}, fully_processed={}",
        epochs_to_process,
        actual_end_epoch,
        fully_processed
    );

    let mut total_rewards: u128 = 0;

    for epoch in start_epoch..=actual_end_epoch {
        let epoch_total_stake = get_epoch_snapshot(state, epoch, current_epoch);
        if epoch_total_stake == 0 {
            log_msg!("[REWARD_CALC] epoch {} has 0 total_stake, skipping", epoch);
            continue;
        }

        let epoch_halving_phase = calculate_halving_phase_for_epoch(epoch);
        let daily_staker_allocation =
            get_staker_allocation_from_ratio(state.staker_reward_percentage, epoch_halving_phase);
        let epoch_reward = (remaining_stake as u128)
            .checked_mul(daily_staker_allocation as u128)
            .and_then(|v| v.checked_div(epoch_total_stake as u128))
            .unwrap_or(0);

        log_msg!(
            "[REWARD_CALC] epoch={}: total_stake={}, daily_alloc={}, epoch_reward={}",
            epoch,
            epoch_total_stake,
            daily_staker_allocation,
            epoch_reward
        );

        total_rewards = total_rewards.saturating_add(epoch_reward);
    }

    let rewards = u64::try_from(total_rewards).unwrap_or(u64::MAX);

    log_msg!(
        "[REWARD_CALC] FINAL: total_rewards={}, processing epochs {}..={}",
        rewards,
        start_epoch,
        actual_end_epoch
    );

    EpochRewardsResult {
        rewards,
        last_processed_epoch: actual_end_epoch,
        fully_processed,
    }
}

// =============================================================================
// STAKE ACTIVATION
// =============================================================================

pub fn activate_stake_if_needed(stake_pda: &mut StakePDA, current_epoch: u64) -> bool {
    if stake_pda.is_pending && current_epoch >= stake_pda.activation_epoch {
        stake_pda.is_pending = false;
        log_msg!(
            "Stake activated at epoch {} (current: {})",
            stake_pda.activation_epoch,
            current_epoch
        );
        true
    } else {
        false
    }
}
