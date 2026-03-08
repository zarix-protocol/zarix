//! Cancel Proposal Handler

use borsh::BorshSerialize;
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
};

use crate::constants::PROPOSAL_EXPIRY_SECONDS;
use crate::instruction::ProposalCategory;
use crate::log_msg;
use crate::state::*;
use crate::utils::*;

pub fn cancel_proposal(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    category: ProposalCategory,
) -> ProgramResult {
    log_msg!("Instruction: CancelProposal in {:?} category", category);

    let accounts_iter = &mut accounts.iter();
    let canceller = next_account_info(accounts_iter)?;
    let program_state_info = next_account_info(accounts_iter)?;
    let clock_info = next_account_info(accounts_iter)?;
    let user_account_info = next_account_info(accounts_iter)?;

    require_signer(canceller)?;
    require_clock_sysvar(clock_info)?;
    require_program_owner(program_state_info, program_id, "Program state")?;

    let mut state = load_program_state_checked(program_state_info, program_id)?;

    let (has_proposal, proposer, proposed_at, proposal_has_quorum) = match category {
        ProposalCategory::Standard => (
            state.has_standard_proposal,
            state.standard_proposal.proposer,
            state.standard_proposal.proposed_at,
            crate::utils::has_quorum(
                &state.standard_proposal,
                state.total_network_staked,
                state.quorum_percent,
            ),
        ),
        ProposalCategory::Critical => (
            state.has_critical_proposal,
            state.critical_proposal.proposer,
            state.critical_proposal.proposed_at,
            crate::utils::has_quorum(
                &state.critical_proposal,
                state.total_network_staked,
                state.quorum_percent,
            ),
        ),
        ProposalCategory::Upgrade => (
            state.has_upgrade_proposal,
            state.upgrade_proposal.proposer,
            state.upgrade_proposal.proposed_at,
            crate::utils::has_quorum(
                &state.upgrade_proposal,
                state.total_network_staked,
                state.quorum_percent,
            ),
        ),
    };

    if !has_proposal {
        solana_program::msg!("No pending proposal in {:?} category", category);
        return Err(ProgramError::Custom(106));
    }

    match category {
        ProposalCategory::Standard => {
            log_msg!("Proposal type: {:?}", state.standard_proposal.change_type)
        }
        ProposalCategory::Critical => {
            log_msg!("Proposal type: {:?}", state.critical_proposal.change_type)
        }
        ProposalCategory::Upgrade => {
            log_msg!("Proposal type: {:?}", state.upgrade_proposal.change_type)
        }
    }

    let is_proposer = proposer == *canceller.key;

    let clock_data = clock_info.data.borrow();
    let clock = deserialize_clock(&clock_data)?;
    let proposal_age = clock.unix_timestamp - proposed_at;
    let is_expired = proposal_age > PROPOSAL_EXPIRY_SECONDS;

    if is_proposer && proposal_has_quorum && !is_expired {
        solana_program::msg!("Cannot cancel proposal after quorum has been reached");
        return Err(ProgramError::Custom(155));
    }

    let mut can_eligible_cancel = false;
    if is_expired && !is_proposer {
        // Load user account to check voting power
        if user_account_info.data_len() > 0 {
            require_program_owner(user_account_info, program_id, "User account")?;
            let user_account = load_user_account(user_account_info)?;

            // Verify user account belongs to canceller
            if user_account.owner == *canceller.key {
                // Check if user has minimum voting power to propose (same requirement as creating proposals)
                if user_account.voting_power >= state.min_voting_power_to_propose {
                    can_eligible_cancel = true;
                    log_msg!(
                        "Eligible canceller with {} voting power (min required: {})",
                        user_account.voting_power,
                        state.min_voting_power_to_propose
                    );
                }
            }
        }
    }

    if !is_proposer && !can_eligible_cancel {
        if is_expired {
            solana_program::msg!(
                "Insufficient voting power to cancel expired proposal. Need {} voting power.",
                state.min_voting_power_to_propose
            );
        } else {
            solana_program::msg!(
                "Only proposer can cancel. Or wait {} more seconds for expiry.",
                PROPOSAL_EXPIRY_SECONDS - proposal_age
            );
        }
        return Err(ProgramError::Custom(112));
    }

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
            // Clear pending upgrade info
            state.pending_upgrade_buffer = Pubkey::default();
            state.pending_upgrade_code_hash = [0u8; 32];
        }
    }

    state.serialize(&mut &mut program_state_info.data.borrow_mut()[..])?;

    if is_proposer {
        log_msg!("{:?} proposal cancelled by proposer", category);
    } else {
        log_msg!(
            "{:?} proposal cancelled by eligible community member (expired without quorum)",
            category
        );
    }

    Ok(())
}
