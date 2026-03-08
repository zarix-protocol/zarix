//! Release Partnership Tokens Handler

use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program::invoke_signed,
    program_error::ProgramError,
    pubkey::Pubkey,
    sysvar::{rent::Rent, SysvarSerialize},
};

use crate::constants::*;
use crate::instruction::ChangeType;
use crate::log_msg;
use crate::state::{Proposal, *};
use crate::utils::*;

/// Release partnership tokens after governance approval
#[inline(never)]
pub fn release_partnership(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    amount: u64,
    recipient: Pubkey,
    lock_duration_days: u64,
    purpose_hash: [u8; 32],
) -> ProgramResult {
    log_msg!("Instruction: ReleasePartnership");

    let accounts_iter = &mut accounts.iter();
    let executor = next_account_info(accounts_iter)?;
    let treasury_state_info = next_account_info(accounts_iter)?;
    let program_state_info = next_account_info(accounts_iter)?;
    let token_mint_info = next_account_info(accounts_iter)?;
    let recipient_token_account = next_account_info(accounts_iter)?;
    let partnership_release_info = next_account_info(accounts_iter)?;
    let vault_pda_account = next_account_info(accounts_iter)?;
    let token_program = next_account_info(accounts_iter)?;
    let system_program = next_account_info(accounts_iter)?;
    let rent_info = next_account_info(accounts_iter)?;
    let clock_info = next_account_info(accounts_iter)?;

    require_signer(executor)?;
    require_token_program(token_program)?;
    require_system_program(system_program)?;
    require_clock_sysvar(clock_info)?;
    require_program_owner(treasury_state_info, program_id, "Treasury state")?;
    require_program_owner(program_state_info, program_id, "Program state")?;

    let mut treasury = load_treasury_state_internal(treasury_state_info)?;
    let mut state = load_program_state_checked(program_state_info, program_id)?;

    // ApprovePartnership is in Critical category (requires 80% supermajority)
    let proposal = &state.critical_proposal;

    if !proposal.is_executed {
        solana_program::msg!("No executed critical proposal found - call ExecuteProposal first");
        return Err(ProgramError::Custom(206));
    }

    match &proposal.change_type {
        ChangeType::ApprovePartnership {
            amount: approved_amount,
            recipient: approved_recipient,
            lock_duration_days: approved_lock,
            purpose_hash: approved_hash,
        } => {
            if *approved_amount != amount {
                solana_program::msg!(
                    "Amount mismatch: approved {}, got {}",
                    approved_amount,
                    amount
                );
                return Err(ProgramError::Custom(207));
            }
            if *approved_recipient != recipient {
                solana_program::msg!("Recipient mismatch");
                return Err(ProgramError::Custom(207));
            }
            if *approved_lock != lock_duration_days {
                solana_program::msg!("Lock duration mismatch");
                return Err(ProgramError::Custom(207));
            }
            if *approved_hash != purpose_hash {
                solana_program::msg!("Purpose hash mismatch");
                return Err(ProgramError::Custom(207));
            }
        }
        _ => {
            solana_program::msg!("Invalid proposal type for partnership release");
            return Err(ProgramError::Custom(208));
        }
    }

    // Critical category requires supermajority (use state value - governance adjustable)
    if proposal.unique_voter_count < state.min_voters_supermajority {
        solana_program::msg!(
            "Minimum voters not reached: {} / {} required",
            proposal.unique_voter_count,
            state.min_voters_supermajority
        );
        return Err(ProgramError::Custom(146));
    }

    if !has_quorum(proposal, state.total_network_staked, state.quorum_percent) {
        solana_program::msg!("Quorum not reached ({}% required)", state.quorum_percent);
        return Err(ProgramError::Custom(110));
    }
    if !has_supermajority(proposal) {
        solana_program::msg!("Supermajority (80%) not reached for partnership release");
        return Err(ProgramError::Custom(110));
    }

    let clock_data = clock_info.data.borrow();
    let clock = deserialize_clock(&clock_data)?;
    if clock.unix_timestamp < proposal.execution_timestamp {
        solana_program::msg!("Timelock not passed");
        return Err(ProgramError::Custom(111));
    }

    if amount == 0 {
        solana_program::msg!("Amount must be greater than 0");
        return Err(ProgramError::InvalidArgument);
    }

    let remaining_budget = treasury
        .partnership_total_budget
        .saturating_sub(treasury.partnership_total_released);
    if amount > remaining_budget {
        solana_program::msg!(
            "Amount {} exceeds remaining partnership budget {}",
            amount,
            remaining_budget
        );
        return Err(ProgramError::Custom(209));
    }

    let (vault_pda, vault_bump) = Pubkey::find_program_address(&[b"vault"], program_id);
    if vault_pda_account.key != &vault_pda {
        solana_program::msg!("Invalid vault PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    if token_mint_info.key != &treasury.token_mint {
        solana_program::msg!("Token mint mismatch");
        return Err(ProgramError::InvalidAccountData);
    }

    let partnership_index = treasury.partnership_count;

    if lock_duration_days > 0 {
        log_msg!(
            "Creating locked partnership release for {} days",
            lock_duration_days
        );

        let (partnership_pda, partnership_bump) = Pubkey::find_program_address(
            &[b"partnership", &partnership_index.to_le_bytes()],
            program_id,
        );
        if partnership_release_info.key != &partnership_pda {
            solana_program::msg!("Invalid partnership release PDA");
            return Err(ProgramError::InvalidAccountData);
        }

        let rent = Rent::from_account_info(rent_info)?;
        let space = std::mem::size_of::<PartnershipRelease>();
        let lamports = rent.minimum_balance(space);

        create_pda_account_safe(
            executor,
            partnership_release_info,
            system_program,
            space as u64,
            lamports,
            program_id,
            &[
                b"partnership",
                &partnership_index.to_le_bytes(),
                &[partnership_bump],
            ],
        )?;

        let lock_end_timestamp = clock
            .unix_timestamp
            .saturating_add((lock_duration_days as i64) * DEFAULT_SECONDS_PER_DAY);

        let partnership_release = PartnershipRelease {
            discriminator: PARTNERSHIP_RELEASE_DISCRIMINATOR,
            partnership_index,
            recipient,
            amount,
            lock_duration_days,
            lock_end_timestamp,
            amount_unlocked: 0,
            release_timestamp: clock.unix_timestamp,
            purpose_hash,
            is_fully_unlocked: false,
            _reserved: [0u8; 63],
        };

        partnership_release.serialize(&mut &mut partnership_release_info.data.borrow_mut()[..])?;

        log_msg!(
            "Partnership {} created: {} ZARIX locked until {}",
            partnership_index,
            amount / 1_000_000_000,
            lock_end_timestamp
        );
    } else {
        log_msg!(
            "Direct partnership release: {} ZARIX",
            amount / 1_000_000_000
        );

        let recipient_acc = unpack_token_account_checked(recipient_token_account, "Recipient")?;
        if recipient_acc.owner != recipient {
            solana_program::msg!("Recipient token account owner mismatch");
            return Err(ProgramError::Custom(145));
        }
        if recipient_acc.mint != treasury.token_mint {
            solana_program::msg!("Recipient token account mint mismatch");
            return Err(ProgramError::InvalidAccountData);
        }

        let new_total_supply = state
            .total_supply
            .checked_add(amount)
            .ok_or(ProgramError::InvalidAccountData)?;
        if new_total_supply > MAX_SUPPLY {
            solana_program::msg!(
                "Supply cap reached: minting {} would exceed MAX_SUPPLY",
                amount
            );
            return Err(ProgramError::Custom(1));
        }

        invoke_signed(
            &spl_token::instruction::mint_to(
                token_program.key,
                token_mint_info.key,
                recipient_token_account.key,
                &vault_pda,
                &[],
                amount,
            )?,
            &[
                token_mint_info.clone(),
                recipient_token_account.clone(),
                vault_pda_account.clone(),
                token_program.clone(),
            ],
            &[&[b"vault", &[vault_bump]]],
        )?;

        state.total_supply = new_total_supply;
    }

    treasury.partnership_total_released = treasury
        .partnership_total_released
        .checked_add(amount)
        .ok_or(ProgramError::InvalidAccountData)?;
    treasury.partnership_count = treasury
        .partnership_count
        .checked_add(1)
        .ok_or(ProgramError::InvalidAccountData)?;
    treasury.serialize(&mut &mut treasury_state_info.data.borrow_mut()[..])?;

    // Clear proposal to prevent replay
    state.critical_proposal = Proposal::default();
    state.has_critical_proposal = false;
    state.serialize(&mut &mut program_state_info.data.borrow_mut()[..])?;

    log_msg!(
        "Partnership release successful: {} ZARIX to {}",
        amount / 1_000_000_000,
        recipient
    );
    log_msg!(
        "Total partnership released: {} / {} ZARIX",
        treasury.partnership_total_released / 1_000_000_000,
        treasury.partnership_total_budget / 1_000_000_000
    );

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
