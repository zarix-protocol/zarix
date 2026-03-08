//! Voting Handlers

use borsh::BorshSerialize;
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
};

use crate::constants::*;
use crate::instruction::ProposalCategory;
use crate::log_msg;
use crate::state::Proposal;
use crate::utils::{self, *};

fn get_proposal_by_category(
    state: &mut crate::state::ProgramState,
    category: ProposalCategory,
) -> (&mut Proposal, bool) {
    match category {
        ProposalCategory::Standard => (&mut state.standard_proposal, state.has_standard_proposal),
        ProposalCategory::Critical => (&mut state.critical_proposal, state.has_critical_proposal),
        ProposalCategory::Upgrade => (&mut state.upgrade_proposal, state.has_upgrade_proposal),
    }
}

fn get_last_voted_timestamp(
    user_account: &crate::state::UserAccount,
    category: ProposalCategory,
) -> i64 {
    match category {
        ProposalCategory::Standard => user_account.last_voted_standard_proposal,
        ProposalCategory::Critical => user_account.last_voted_critical_proposal,
        ProposalCategory::Upgrade => user_account.last_voted_upgrade_proposal,
    }
}

pub fn set_last_voted_timestamp(
    user_account: &mut crate::state::UserAccount,
    category: ProposalCategory,
    timestamp: i64,
) {
    match category {
        ProposalCategory::Standard => user_account.last_voted_standard_proposal = timestamp,
        ProposalCategory::Critical => user_account.last_voted_critical_proposal = timestamp,
        ProposalCategory::Upgrade => user_account.last_voted_upgrade_proposal = timestamp,
    }
}

/// Vote yes on active proposal
#[inline(never)]
pub fn approve_proposal(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    category: ProposalCategory,
) -> ProgramResult {
    log_msg!("Instruction: VoteYes on {:?} category", category);

    let accounts_iter = &mut accounts.iter();
    let voter = next_account_info(accounts_iter)?;
    let program_state_info = next_account_info(accounts_iter)?;
    let user_account_info = next_account_info(accounts_iter)?;
    let clock_info = next_account_info(accounts_iter)?;

    require_signer(voter)?;
    require_clock_sysvar(clock_info)?;
    require_program_owner(program_state_info, program_id, "Program state")?;
    require_program_owner(user_account_info, program_id, "User account")?;

    let mut state = load_program_state_checked(program_state_info, program_id)?;
    let mut user_account = load_user_account(user_account_info)?;

    if user_account.owner != *voter.key {
        solana_program::msg!("User account mismatch");
        return Err(ProgramError::InvalidAccountData);
    }

    let raw_voting_power = get_user_voting_power(&user_account);
    if raw_voting_power == 0 {
        solana_program::msg!("Must have staked tokens to vote");
        return Err(ProgramError::Custom(141));
    }

    let clock_data = clock_info.data.borrow();
    let clock = deserialize_clock(&clock_data)?;
    drop(clock_data);

    if user_account.snapshot_set_at > 0
        && clock.unix_timestamp - user_account.snapshot_set_at > PROPOSAL_EXPIRY_SECONDS
    {
        user_account.voting_power_snapshot = user_account.voting_power;
        user_account.snapshot_set_at = 0;
    }

    let total_network_staked = state.total_network_staked;
    let quorum_percent = state.quorum_percent;
    let min_voters_standard = state.min_voters_standard;
    let min_voters_supermajority = state.min_voters_supermajority;
    let min_voters_upgrade = state.min_voters_upgrade;
    let timelock_seconds = state.timelock_seconds;

    let (proposal, has_proposal) = get_proposal_by_category(&mut state, category);

    if !has_proposal || !proposal.is_active {
        solana_program::msg!("No active proposal in {:?} category", category);
        return Err(ProgramError::Custom(106));
    }

    if clock.unix_timestamp - proposal.proposed_at > PROPOSAL_EXPIRY_SECONDS {
        solana_program::msg!("Proposal expired after {} days", PROPOSAL_EXPIRY_DAYS);
        proposal.is_active = false;
        state.serialize(&mut &mut program_state_info.data.borrow_mut()[..])?;
        return Err(ProgramError::Custom(106));
    }

    log_msg!("Proposal type: {:?}", proposal.change_type);

    let last_voted = get_last_voted_timestamp(&user_account, category);
    if last_voted == proposal.proposed_at {
        solana_program::msg!("Already voted on this {:?} proposal", category);
        return Err(ProgramError::Custom(144));
    }

    // Use >= to prevent same-second boundary exploitation
    if user_account.first_stake_timestamp >= proposal.proposed_at {
        solana_program::msg!(
            "Snapshot protection: stake created after proposal (stake: {}, proposal: {})",
            user_account.first_stake_timestamp,
            proposal.proposed_at
        );
        return Err(ProgramError::Custom(143));
    }

    // Flash-stake protection: if user staked after this proposal, cap VP to pre-stake snapshot
    // Use >= to prevent same-second boundary exploitation
    let voting_power = if user_account.snapshot_set_at > 0
        && user_account.snapshot_set_at >= proposal.proposed_at
    {
        let capped = user_account.voting_power_snapshot;
        log_msg!(
            "VP capped by snapshot: {} -> {} (staked after proposal)",
            raw_voting_power,
            capped
        );
        if capped == 0 {
            solana_program::msg!("All voting power is from post-proposal stakes");
            return Err(ProgramError::Custom(143));
        }
        capped
    } else {
        raw_voting_power
    };

    proposal.votes_for = proposal
        .votes_for
        .checked_add(voting_power)
        .ok_or(ProgramError::InvalidAccountData)?;
    proposal.total_voted = proposal
        .total_voted
        .checked_add(voting_power)
        .ok_or(ProgramError::InvalidAccountData)?;
    proposal.unique_voter_count = proposal
        .unique_voter_count
        .checked_add(1)
        .ok_or(ProgramError::InvalidAccountData)?;

    if proposal.execution_timestamp == 0 {
        let approved = utils::is_proposal_fully_approved(
            proposal,
            category,
            total_network_staked,
            quorum_percent,
            min_voters_standard,
            min_voters_supermajority,
            min_voters_upgrade,
        );
        if approved {
            let timelock =
                utils::get_timelock_for_change_type_with(&proposal.change_type, timelock_seconds);
            proposal.execution_timestamp = clock.unix_timestamp + timelock;
            log_msg!(
                "Proposal approved! Timelock started: {} seconds from now",
                timelock
            );
        }
    }

    set_last_voted_timestamp(&mut user_account, category, proposal.proposed_at);
    #[allow(unused_variables)]
    let unique_voters = proposal.unique_voter_count;
    user_account.serialize(&mut &mut user_account_info.data.borrow_mut()[..])?;
    state.serialize(&mut &mut program_state_info.data.borrow_mut()[..])?;

    log_msg!(
        "Vote YES: {} voting power, {} unique voters",
        voting_power,
        unique_voters
    );

    Ok(())
}

/// Vote no on active proposal
#[inline(never)]
pub fn reject_proposal(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    category: ProposalCategory,
) -> ProgramResult {
    log_msg!("Instruction: VoteNo on {:?} category", category);

    let accounts_iter = &mut accounts.iter();
    let voter = next_account_info(accounts_iter)?;
    let program_state_info = next_account_info(accounts_iter)?;
    let user_account_info = next_account_info(accounts_iter)?;
    let clock_info = next_account_info(accounts_iter)?;

    require_signer(voter)?;
    require_clock_sysvar(clock_info)?;
    require_program_owner(program_state_info, program_id, "Program state")?;
    require_program_owner(user_account_info, program_id, "User account")?;

    let mut state = load_program_state_checked(program_state_info, program_id)?;
    let mut user_account = load_user_account(user_account_info)?;

    if user_account.owner != *voter.key {
        solana_program::msg!("User account mismatch");
        return Err(ProgramError::InvalidAccountData);
    }

    let raw_voting_power = get_user_voting_power(&user_account);
    if raw_voting_power == 0 {
        solana_program::msg!("Must have staked tokens to vote");
        return Err(ProgramError::Custom(141));
    }

    let clock_data = clock_info.data.borrow();
    let clock = deserialize_clock(&clock_data)?;
    drop(clock_data);

    // Auto-reset stale VP snapshots (older than proposal expiry window)
    if user_account.snapshot_set_at > 0
        && clock.unix_timestamp - user_account.snapshot_set_at > PROPOSAL_EXPIRY_SECONDS
    {
        user_account.voting_power_snapshot = user_account.voting_power;
        user_account.snapshot_set_at = 0;
    }

    let min_voters_for_category = match category {
        ProposalCategory::Standard => state.min_voters_standard,
        ProposalCategory::Critical => state.min_voters_supermajority,
        ProposalCategory::Upgrade => state.min_voters_upgrade,
    };

    let (proposal, has_proposal) = get_proposal_by_category(&mut state, category);

    if !has_proposal || !proposal.is_active {
        solana_program::msg!("No active proposal in {:?} category", category);
        return Err(ProgramError::Custom(106));
    }

    if clock.unix_timestamp - proposal.proposed_at > PROPOSAL_EXPIRY_SECONDS {
        solana_program::msg!("Proposal expired after {} days", PROPOSAL_EXPIRY_DAYS);
        proposal.is_active = false;
        state.serialize(&mut &mut program_state_info.data.borrow_mut()[..])?;
        return Err(ProgramError::Custom(106));
    }

    log_msg!("Proposal type: {:?}", proposal.change_type);

    let last_voted = get_last_voted_timestamp(&user_account, category);
    if last_voted == proposal.proposed_at {
        solana_program::msg!("Already voted on this {:?} proposal", category);
        return Err(ProgramError::Custom(144));
    }

    // Use >= to prevent same-second boundary exploitation
    if user_account.first_stake_timestamp >= proposal.proposed_at {
        solana_program::msg!(
            "Snapshot protection: stake created after proposal (stake: {}, proposal: {})",
            user_account.first_stake_timestamp,
            proposal.proposed_at
        );
        return Err(ProgramError::Custom(143));
    }

    // Flash-stake protection: if user staked after this proposal, cap VP to pre-stake snapshot
    // Use >= to prevent same-second boundary exploitation
    let voting_power = if user_account.snapshot_set_at > 0
        && user_account.snapshot_set_at >= proposal.proposed_at
    {
        let capped = user_account.voting_power_snapshot;
        log_msg!(
            "VP capped by snapshot: {} -> {} (staked after proposal)",
            raw_voting_power,
            capped
        );
        if capped == 0 {
            solana_program::msg!("All voting power is from post-proposal stakes");
            return Err(ProgramError::Custom(143));
        }
        capped
    } else {
        raw_voting_power
    };

    proposal.votes_against = proposal
        .votes_against
        .checked_add(voting_power)
        .ok_or(ProgramError::InvalidAccountData)?;
    proposal.total_voted = proposal
        .total_voted
        .checked_add(voting_power)
        .ok_or(ProgramError::InvalidAccountData)?;
    proposal.unique_voter_count = proposal
        .unique_voter_count
        .checked_add(1)
        .ok_or(ProgramError::InvalidAccountData)?;

    let min_participation_for_rejection = (min_voters_for_category + 1) / 2;

    let mut vetoed = false;
    if proposal.unique_voter_count >= min_participation_for_rejection {
        let approval_threshold_for_category = match category {
            ProposalCategory::Standard => APPROVAL_THRESHOLD,
            ProposalCategory::Critical => SUPERMAJORITY_THRESHOLD,
            ProposalCategory::Upgrade => UPGRADE_APPROVAL_THRESHOLD,
        };
        let rejection_threshold = ((proposal.total_voted as u128)
            * (100 - approval_threshold_for_category) as u128
            / 100) as u64;

        if proposal.votes_against > rejection_threshold {
            log_msg!(
                "{:?} proposal defeated by community veto - cannot reach approval threshold",
                category
            );
            proposal.is_active = false;
            vetoed = true;
        }
    }

    set_last_voted_timestamp(&mut user_account, category, proposal.proposed_at);
    #[allow(unused_variables)]
    let unique_voters = proposal.unique_voter_count;

    // Clear proposal slot after veto
    if vetoed {
        match category {
            ProposalCategory::Standard => {
                state.has_standard_proposal = false;
                state.standard_proposal = Proposal::default();
            }
            ProposalCategory::Critical => {
                state.has_critical_proposal = false;
                state.critical_proposal = Proposal::default();
            }
            ProposalCategory::Upgrade => {
                state.has_upgrade_proposal = false;
                state.upgrade_proposal = Proposal::default();
                state.pending_upgrade_buffer = Pubkey::default();
                state.pending_upgrade_code_hash = [0u8; 32];
            }
        }
        log_msg!("{:?} proposal slot cleared after community veto", category);
    }

    user_account.serialize(&mut &mut user_account_info.data.borrow_mut()[..])?;
    state.serialize(&mut &mut program_state_info.data.borrow_mut()[..])?;

    log_msg!(
        "Vote NO: {} voting power, {} unique voters",
        voting_power,
        unique_voters
    );

    Ok(())
}
