//! Propose Change Handler

use borsh::BorshSerialize;
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
};

use crate::constants::*;
use crate::governance::vote::set_last_voted_timestamp;
use crate::instruction::{ChangeType, ProposalCategory};
use crate::log_msg;
use crate::state::*;
use crate::utils::*;

/// Propose a governance change
#[inline(never)]
pub fn propose_change(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    change_type: ChangeType,
) -> ProgramResult {
    log_msg!("Instruction: ProposeChange");

    let accounts_iter = &mut accounts.iter();
    let proposer = next_account_info(accounts_iter)?;
    let program_state_info = next_account_info(accounts_iter)?;
    let user_account_info = next_account_info(accounts_iter)?;
    let clock_info = next_account_info(accounts_iter)?;

    log_msg!("Proposer: {}", proposer.key);
    log_msg!(
        "Program state: {}, owner: {}, len: {}",
        program_state_info.key,
        program_state_info.owner,
        program_state_info.data_len()
    );
    log_msg!(
        "User account: {}, owner: {}, len: {}",
        user_account_info.key,
        user_account_info.owner,
        user_account_info.data_len()
    );

    require_signer(proposer)?;
    log_msg!("Signer check passed");

    require_program_owner(program_state_info, program_id, "Program state")?;
    log_msg!("Program state owner check passed");

    require_program_owner(user_account_info, program_id, "User account")?;
    log_msg!("User account owner check passed");

    require_clock_sysvar(clock_info)?;
    log_msg!("Clock check passed");

    let mut state = load_program_state_checked(program_state_info, program_id)?;
    log_msg!("Program state loaded");

    let mut user_account = load_user_account(user_account_info)?;
    log_msg!("User account loaded");

    if user_account.owner != *proposer.key {
        solana_program::msg!("User account mismatch");
        return Err(ProgramError::InvalidAccountData);
    }

    let voting_power = get_user_voting_power(&user_account);

    if voting_power == 0 {
        solana_program::msg!("Must have staked tokens to propose changes");
        return Err(ProgramError::Custom(141));
    }

    if voting_power < state.min_voting_power_to_propose {
        solana_program::msg!(
            "Insufficient voting power: {} < {} required",
            voting_power,
            state.min_voting_power_to_propose
        );
        return Err(ProgramError::Custom(147));
    }

    let category = change_type.category();
    log_msg!("Proposal category: {:?}", category);

    let has_active_in_category = match category {
        ProposalCategory::Standard => {
            state.has_standard_proposal && state.standard_proposal.is_active
        }
        ProposalCategory::Critical => {
            state.has_critical_proposal && state.critical_proposal.is_active
        }
        ProposalCategory::Upgrade => state.has_upgrade_proposal && state.upgrade_proposal.is_active,
    };

    if has_active_in_category {
        solana_program::msg!("Active proposal already exists in {:?} category", category);
        return Err(ProgramError::Custom(102));
    }

    // Block new proposals if executed one awaits treasury apply
    let has_unapplied_executed = match category {
        ProposalCategory::Standard => {
            state.standard_proposal.is_executed
                && state.standard_proposal.proposed_at > state.last_applied_standard_nonce
        }
        ProposalCategory::Critical => {
            state.critical_proposal.is_executed
                && state.critical_proposal.proposed_at > state.last_applied_critical_nonce
        }
        ProposalCategory::Upgrade => false, // Upgrade proposals don't need apply step
    };
    if has_unapplied_executed {
        solana_program::msg!(
            "Executed {:?} proposal awaits treasury apply, cannot overwrite",
            category
        );
        return Err(ProgramError::Custom(102));
    }

    validate_change_type(&change_type, &state)?;

    let clock_data = clock_info.data.borrow();
    let clock = deserialize_clock(&clock_data)?;

    let proposal = Proposal {
        change_type: change_type.clone(),
        proposer: *proposer.key,
        proposed_at: clock.unix_timestamp,
        votes_for: voting_power,
        votes_against: 0,
        total_voted: voting_power,
        execution_timestamp: 0,
        is_active: true,
        is_executed: false,
        unique_voter_count: 1,
        // Snapshot total staked at proposal creation for immutable quorum
        snapshot_total_staked: state
            .total_network_staked
            .saturating_add(state.pending_network_stake),
    };

    match category {
        ProposalCategory::Standard => {
            state.has_standard_proposal = true;
            state.standard_proposal = proposal;
        }
        ProposalCategory::Critical => {
            state.has_critical_proposal = true;
            state.critical_proposal = proposal;
        }
        ProposalCategory::Upgrade => {
            // Store buffer info for execution
            if let ChangeType::UpgradeProgram { buffer, code_hash } = &change_type {
                state.pending_upgrade_buffer = *buffer;
                state.pending_upgrade_code_hash = *code_hash;
            }
            state.has_upgrade_proposal = true;
            state.upgrade_proposal = proposal;
        }
    }

    set_last_voted_timestamp(&mut user_account, category, clock.unix_timestamp);

    user_account.serialize(&mut &mut user_account_info.data.borrow_mut()[..])?;
    state.serialize(&mut &mut program_state_info.data.borrow_mut()[..])?;

    log_msg!("Proposal created in {:?} category", category);
    log_msg!("Proposal type: {:?}", change_type);
    log_msg!("Proposer voting power: {}", voting_power);

    Ok(())
}

pub fn validate_change_type(change_type: &ChangeType, _state: &ProgramState) -> ProgramResult {
    match change_type {
        ChangeType::UpdateMinStakeAmount { new_min_amount } => {
            if !(MIN_STAKE_AMOUNT_LOWER..=MIN_STAKE_AMOUNT_UPPER).contains(new_min_amount) {
                solana_program::msg!(
                    "Invalid min stake amount: {} - {} ZARIX",
                    MIN_STAKE_AMOUNT_LOWER,
                    MIN_STAKE_AMOUNT_UPPER
                );
                return Err(ProgramError::InvalidArgument);
            }
        }
        ChangeType::UpdateMinVotingPowerToPropose {
            new_min_voting_power,
        } => {
            if !(MIN_VOTING_POWER_TO_PROPOSE_LOWER..=MIN_VOTING_POWER_TO_PROPOSE_UPPER)
                .contains(new_min_voting_power)
            {
                solana_program::msg!(
                    "Invalid min voting power: {} - {} ZARIX",
                    MIN_VOTING_POWER_TO_PROPOSE_LOWER,
                    MIN_VOTING_POWER_TO_PROPOSE_UPPER
                );
                return Err(ProgramError::InvalidArgument);
            }
        }
        ChangeType::UpdateClaimPeriod { new_period_seconds } => {
            if !(*new_period_seconds >= MIN_CLAIM_PERIOD_SECONDS
                && *new_period_seconds <= MAX_CLAIM_PERIOD_SECONDS)
            {
                solana_program::msg!("Invalid claim period");
                return Err(ProgramError::InvalidArgument);
            }
        }
        ChangeType::UpdateTimelock { new_seconds } => {
            if *new_seconds < EMERGENCY_TIMELOCK_SECONDS || *new_seconds > MAX_TIMELOCK_SECONDS {
                solana_program::msg!("Timelock must be between 24 hours and 7 days");
                return Err(ProgramError::InvalidArgument);
            }
        }
        ChangeType::UpdateQuorum { new_quorum_percent } => {
            if (*new_quorum_percent as u64) < MIN_QUORUM_PERCENT
                || (*new_quorum_percent as u64) > MAX_QUORUM_PERCENT
            {
                solana_program::msg!(
                    "Quorum must be between {}% and {}%",
                    MIN_QUORUM_PERCENT,
                    MAX_QUORUM_PERCENT
                );
                return Err(ProgramError::InvalidArgument);
            }
        }
        ChangeType::SetPause { .. } => {}
        ChangeType::AddLPGauge { pool_mint } => {
            if *pool_mint == Pubkey::default() {
                solana_program::msg!("Pool mint cannot be default pubkey");
                return Err(ProgramError::InvalidArgument);
            }
        }
        ChangeType::DeactivateLPGauge { gauge } => {
            if *gauge == Pubkey::default() {
                solana_program::msg!("Gauge cannot be default pubkey");
                return Err(ProgramError::InvalidArgument);
            }
        }
        ChangeType::UpdateAllocationRatio { staker_percentage } => {
            if *staker_percentage < MIN_STAKER_PERCENTAGE
                || *staker_percentage > MAX_STAKER_PERCENTAGE
            {
                solana_program::msg!(
                    "Staker percentage must be between {}% and {}%",
                    MIN_STAKER_PERCENTAGE,
                    MAX_STAKER_PERCENTAGE
                );
                return Err(ProgramError::InvalidArgument);
            }
            let lp_percentage = 100 - staker_percentage;
            solana_program::msg!(
                "Proposed ratio: {}% Stakers / {}% LPs",
                staker_percentage,
                lp_percentage
            );
        }
        ChangeType::UpdateVotingMultipliers {
            multiplier_1_year,
            multiplier_2_year,
            multiplier_3_year,
            multiplier_4_year,
            multiplier_5_year,
            multiplier_6_year,
            multiplier_7_year,
        } => {
            let multipliers = [
                *multiplier_1_year,
                *multiplier_2_year,
                *multiplier_3_year,
                *multiplier_4_year,
                *multiplier_5_year,
                *multiplier_6_year,
                *multiplier_7_year,
            ];
            for m in &multipliers {
                if *m < MIN_VOTING_MULTIPLIER || *m > MAX_VOTING_MULTIPLIER {
                    solana_program::msg!("Voting multipliers must be between 1.0x and 10.0x");
                    return Err(ProgramError::InvalidArgument);
                }
            }
            for i in 1..multipliers.len() {
                if multipliers[i] < multipliers[i - 1] {
                    solana_program::msg!(
                        "Voting multipliers must be non-decreasing with lock duration"
                    );
                    return Err(ProgramError::InvalidArgument);
                }
            }
        }
        ChangeType::UpdateLPMultipliers {
            multiplier_no_lock,
            multiplier_7_days,
            multiplier_30_days,
            multiplier_90_days,
            multiplier_180_days,
            multiplier_365_days,
        } => {
            let multipliers = [
                *multiplier_no_lock,
                *multiplier_7_days,
                *multiplier_30_days,
                *multiplier_90_days,
                *multiplier_180_days,
                *multiplier_365_days,
            ];
            for m in &multipliers {
                if *m < MIN_LP_MULTIPLIER || *m > MAX_LP_MULTIPLIER {
                    solana_program::msg!("LP multipliers must be between 1.0x and 5.0x");
                    return Err(ProgramError::InvalidArgument);
                }
            }
            for i in 1..multipliers.len() {
                if multipliers[i] < multipliers[i - 1] {
                    solana_program::msg!(
                        "LP multipliers must be non-decreasing with lock duration"
                    );
                    return Err(ProgramError::InvalidArgument);
                }
            }
        }
        ChangeType::AdjustEcosystemDevCap { new_cap } => {
            if *new_cap > TREASURY_MAX_MONTHLY_CAP {
                solana_program::msg!(
                    "New cap {} exceeds maximum {}",
                    new_cap,
                    TREASURY_MAX_MONTHLY_CAP
                );
                return Err(ProgramError::InvalidArgument);
            }
        }
        ChangeType::PauseEcosystemDev { .. } => {}
        ChangeType::UpdateDeveloperAddress { new_address } => {
            if *new_address == Pubkey::default() {
                solana_program::msg!("New developer address cannot be default pubkey");
                return Err(ProgramError::InvalidArgument);
            }
        }
        ChangeType::ApprovePartnership {
            amount,
            recipient,
            lock_duration_days: _,
            purpose_hash: _,
        } => {
            if *amount == 0 {
                solana_program::msg!("Partnership amount cannot be zero");
                return Err(ProgramError::InvalidArgument);
            }
            if *recipient == Pubkey::default() {
                solana_program::msg!("Partnership recipient cannot be default pubkey");
                return Err(ProgramError::InvalidArgument);
            }
        }
        ChangeType::UpgradeProgram { buffer, code_hash } => {
            if *buffer == Pubkey::default() {
                solana_program::msg!("Buffer address cannot be default pubkey");
                return Err(ProgramError::InvalidArgument);
            }
            // Validate code_hash is not all zeros (empty)
            if code_hash.iter().all(|&b| b == 0) {
                solana_program::msg!("Code hash cannot be all zeros");
                return Err(ProgramError::InvalidArgument);
            }
        }
        ChangeType::UpdateMinVoters {
            new_min_voters_standard,
            new_min_voters_supermajority,
            new_min_voters_upgrade,
        } => {
            // Can only INCREASE from current values (security protection)
            if *new_min_voters_standard < _state.min_voters_standard {
                solana_program::msg!(
                    "Cannot decrease min_voters_standard: {} < {}",
                    new_min_voters_standard,
                    _state.min_voters_standard
                );
                return Err(ProgramError::InvalidArgument);
            }
            if *new_min_voters_supermajority < _state.min_voters_supermajority {
                solana_program::msg!(
                    "Cannot decrease min_voters_supermajority: {} < {}",
                    new_min_voters_supermajority,
                    _state.min_voters_supermajority
                );
                return Err(ProgramError::InvalidArgument);
            }
            if *new_min_voters_upgrade < _state.min_voters_upgrade {
                solana_program::msg!(
                    "Cannot decrease min_voters_upgrade: {} < {}",
                    new_min_voters_upgrade,
                    _state.min_voters_upgrade
                );
                return Err(ProgramError::InvalidArgument);
            }
            // Cannot exceed maximum (prevents governance deadlock)
            if *new_min_voters_standard > MAX_MIN_VOTERS
                || *new_min_voters_supermajority > MAX_MIN_VOTERS
                || *new_min_voters_upgrade > MAX_MIN_VOTERS
            {
                solana_program::msg!("Min voters cannot exceed {}", MAX_MIN_VOTERS);
                return Err(ProgramError::InvalidArgument);
            }
        }
    }
    Ok(())
}
