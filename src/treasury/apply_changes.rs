//! Apply Treasury Changes
//!
//! Applies governance-approved treasury changes to the TreasuryState.
//! This instruction must be called after a governance proposal is executed
//! for treasury-related changes.

use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
};

use crate::constants::*;
use crate::instruction::{ChangeType, ProposalCategory};
use crate::log_msg;
use crate::state::*;
use crate::utils::*;

/// Apply governance-approved treasury changes
///
/// This instruction applies changes that were approved via governance proposals:
/// - AdjustEcosystemDevCap: Updates the monthly ecosystem development fund cap
/// - PauseEcosystemDev: Pauses/resumes ecosystem development fund releases
/// - UpdateDeveloperAddress: Changes the developer address
///
/// # Requirements
/// - The corresponding governance proposal must have been executed
/// - Parameters must match the executed proposal exactly
///
/// # Accounts
/// 0. `[signer]` Executor (anyone can execute after governance approval)
/// 1. `[writable]` Treasury state PDA
/// 2. `[]` Program state (to verify governance approval was executed)
#[inline(never)]
pub fn apply_treasury_changes(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    change_type: ChangeType,
) -> ProgramResult {
    log_msg!("Instruction: ApplyTreasuryChanges");

    let accounts_iter = &mut accounts.iter();
    let executor = next_account_info(accounts_iter)?;
    let treasury_state_info = next_account_info(accounts_iter)?;
    let program_state_info = next_account_info(accounts_iter)?;

    require_signer(executor)?;
    require_program_owner(treasury_state_info, program_id, "Treasury state")?;
    require_program_owner(program_state_info, program_id, "Program state")?;

    let mut treasury = load_treasury_state_internal(treasury_state_info)?;
    let mut state = load_program_state_checked(program_state_info, program_id)?;

    let expected_category = change_type.category();

    let (executed_proposal, proposal_nonce, last_applied_nonce) = match expected_category {
        ProposalCategory::Standard => {
            if !state.standard_proposal.is_executed {
                solana_program::msg!("No executed Standard proposal found");
                return Err(ProgramError::Custom(206));
            }
            (
                &state.standard_proposal,
                state.standard_proposal.proposed_at,
                state.last_applied_standard_nonce,
            )
        }
        ProposalCategory::Critical => {
            if !state.critical_proposal.is_executed {
                solana_program::msg!("No executed Critical proposal found");
                return Err(ProgramError::Custom(206));
            }
            (
                &state.critical_proposal,
                state.critical_proposal.proposed_at,
                state.last_applied_critical_nonce,
            )
        }
        ProposalCategory::Upgrade => {
            // Upgrade proposals don't apply treasury changes
            solana_program::msg!("Upgrade proposals do not apply to treasury");
            return Err(ProgramError::Custom(208));
        }
    };

    if proposal_nonce <= last_applied_nonce {
        solana_program::msg!("Treasury change already applied (replay attack prevented)");
        solana_program::msg!(
            "Proposal nonce: {}, Last applied: {}",
            proposal_nonce,
            last_applied_nonce
        );
        return Err(ProgramError::Custom(214));
    }

    match (&change_type, &executed_proposal.change_type) {
        (
            ChangeType::AdjustEcosystemDevCap { new_cap },
            ChangeType::AdjustEcosystemDevCap {
                new_cap: approved_cap,
            },
        ) => {
            if new_cap != approved_cap {
                solana_program::msg!(
                    "Cap mismatch: requested {}, approved {}",
                    new_cap,
                    approved_cap
                );
                return Err(ProgramError::Custom(207));
            }
        }
        (
            ChangeType::PauseEcosystemDev { paused },
            ChangeType::PauseEcosystemDev {
                paused: approved_paused,
            },
        ) => {
            if paused != approved_paused {
                solana_program::msg!(
                    "Pause mismatch: requested {}, approved {}",
                    paused,
                    approved_paused
                );
                return Err(ProgramError::Custom(207));
            }
        }
        (
            ChangeType::UpdateDeveloperAddress { new_address },
            ChangeType::UpdateDeveloperAddress {
                new_address: approved_address,
            },
        ) => {
            if new_address != approved_address {
                solana_program::msg!("Developer address mismatch");
                return Err(ProgramError::Custom(207));
            }
        }
        _ => {
            solana_program::msg!(
                "Change type mismatch: requested type does not match executed proposal"
            );
            return Err(ProgramError::Custom(208));
        }
    }

    // Apply the governance-approved change to TreasuryState
    match &change_type {
        ChangeType::AdjustEcosystemDevCap { new_cap } => {
            if *new_cap > TREASURY_MAX_MONTHLY_CAP {
                solana_program::msg!(
                    "New cap {} exceeds maximum {}",
                    new_cap,
                    TREASURY_MAX_MONTHLY_CAP
                );
                return Err(ProgramError::InvalidArgument);
            }

            let old_cap = treasury.ecosystem_dev_monthly_cap;
            treasury.ecosystem_dev_monthly_cap = *new_cap;

            log_msg!(
                "Ecosystem Development Fund cap updated: {} -> {} ZARIX/month",
                old_cap / 1_000_000_000,
                new_cap / 1_000_000_000
            );
        }

        ChangeType::PauseEcosystemDev { paused } => {
            treasury.ecosystem_dev_paused = *paused;

            log_msg!(
                "Ecosystem Development Fund releases {}",
                if *paused { "PAUSED" } else { "RESUMED" }
            );
        }

        ChangeType::UpdateDeveloperAddress { new_address } => {
            if *new_address == Pubkey::default() {
                solana_program::msg!("Developer address cannot be default pubkey");
                return Err(ProgramError::InvalidArgument);
            }

            let old_address = treasury.developer_address;
            treasury.developer_address = *new_address;

            log_msg!(
                "Developer address updated: {} -> {}",
                old_address,
                new_address
            );
        }

        _ => {
            solana_program::msg!("Invalid change type for ApplyTreasuryChanges");
            return Err(ProgramError::InvalidArgument);
        }
    }

    treasury.serialize(&mut &mut treasury_state_info.data.borrow_mut()[..])?;

    match expected_category {
        ProposalCategory::Standard => {
            state.last_applied_standard_nonce = proposal_nonce;
        }
        ProposalCategory::Critical => {
            state.last_applied_critical_nonce = proposal_nonce;
        }
        ProposalCategory::Upgrade => {
            // Upgrade proposals don't apply treasury changes - handled above
            unreachable!()
        }
    }
    state.serialize(&mut &mut program_state_info.data.borrow_mut()[..])?;

    log_msg!("Treasury changes applied successfully");
    log_msg!("Applied nonce: {}", proposal_nonce);

    Ok(())
}

fn load_treasury_state_internal(account: &AccountInfo) -> Result<TreasuryState, ProgramError> {
    let data_ref = account.data.borrow();
    if data_ref.len() < std::mem::size_of::<TreasuryState>() {
        return Err(ProgramError::InvalidAccountData);
    }

    let mut data_slice = &data_ref[..];
    let treasury = TreasuryState::deserialize(&mut data_slice)
        .map_err(|_| ProgramError::InvalidAccountData)?;

    if treasury.discriminator != TREASURY_STATE_DISCRIMINATOR {
        return Err(ProgramError::InvalidAccountData);
    }

    if !treasury.is_initialized {
        return Err(ProgramError::UninitializedAccount);
    }

    Ok(treasury)
}
