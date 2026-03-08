//! Claim Unlocked Partnership Tokens
//!
//! Allows recipients to claim tokens from locked partnership releases
//! after the lock period has expired.

use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program::invoke_signed,
    program_error::ProgramError,
    pubkey::Pubkey,
};

use crate::constants::*;
use crate::log_msg;
use crate::state::*;
use crate::utils::*;

/// Claim unlocked partnership tokens
#[inline(never)]
pub fn claim_partnership_unlock(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    partnership_index: u64,
) -> ProgramResult {
    log_msg!("Instruction: ClaimPartnershipUnlock");

    let accounts_iter = &mut accounts.iter();
    let recipient = next_account_info(accounts_iter)?;
    let partnership_release_info = next_account_info(accounts_iter)?;
    let treasury_state_info = next_account_info(accounts_iter)?;
    let program_state_info = next_account_info(accounts_iter)?;
    let token_mint_info = next_account_info(accounts_iter)?;
    let recipient_token_account = next_account_info(accounts_iter)?;
    let vault_pda_account = next_account_info(accounts_iter)?;
    let token_program = next_account_info(accounts_iter)?;
    let clock_info = next_account_info(accounts_iter)?;

    require_signer(recipient)?;
    require_token_program(token_program)?;
    require_clock_sysvar(clock_info)?;
    require_program_owner(partnership_release_info, program_id, "Partnership release")?;
    require_program_owner(treasury_state_info, program_id, "Treasury state")?;
    require_program_owner(program_state_info, program_id, "Program state")?;

    let (partnership_pda, _) = Pubkey::find_program_address(
        &[b"partnership", &partnership_index.to_le_bytes()],
        program_id,
    );
    if partnership_release_info.key != &partnership_pda {
        solana_program::msg!("Invalid partnership release PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    let mut partnership = load_partnership_release(partnership_release_info)?;

    if partnership.recipient != *recipient.key {
        solana_program::msg!(
            "Unauthorized: expected recipient {}, got {}",
            partnership.recipient,
            recipient.key
        );
        return Err(ProgramError::Custom(210));
    }

    if partnership.is_fully_unlocked {
        solana_program::msg!("Partnership already fully unlocked");
        return Err(ProgramError::Custom(211));
    }

    let clock_data = clock_info.data.borrow();
    let clock = deserialize_clock(&clock_data)?;

    if clock.unix_timestamp < partnership.lock_end_timestamp {
        let remaining = partnership.lock_end_timestamp - clock.unix_timestamp;
        solana_program::msg!("Lock not expired. {} seconds remaining", remaining);
        return Err(ProgramError::Custom(212));
    }

    let claimable_amount = partnership
        .amount
        .saturating_sub(partnership.amount_unlocked);
    if claimable_amount == 0 {
        solana_program::msg!("No tokens to claim");
        return Err(ProgramError::Custom(213));
    }

    let treasury = load_treasury_state_internal(treasury_state_info)?;

    let (vault_pda, vault_bump) = Pubkey::find_program_address(&[b"vault"], program_id);
    if vault_pda_account.key != &vault_pda {
        solana_program::msg!("Invalid vault PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    if token_mint_info.key != &treasury.token_mint {
        solana_program::msg!("Token mint mismatch");
        return Err(ProgramError::InvalidAccountData);
    }

    let recipient_acc = unpack_token_account_checked(recipient_token_account, "Recipient")?;
    if recipient_acc.owner != *recipient.key {
        solana_program::msg!("Recipient token account not owned by recipient");
        return Err(ProgramError::InvalidAccountData);
    }
    if recipient_acc.mint != treasury.token_mint {
        solana_program::msg!("Recipient token account mint mismatch");
        return Err(ProgramError::InvalidAccountData);
    }

    let mut state = load_program_state_checked(program_state_info, program_id)?;

    let new_total_supply = state
        .total_supply
        .checked_add(claimable_amount)
        .ok_or(ProgramError::InvalidAccountData)?;
    if new_total_supply > MAX_SUPPLY {
        solana_program::msg!(
            "Supply cap reached: minting {} would exceed MAX_SUPPLY",
            claimable_amount
        );
        return Err(ProgramError::Custom(1));
    }

    log_msg!(
        "Minting {} ZARIX to recipient",
        claimable_amount / 1_000_000_000
    );

    invoke_signed(
        &spl_token::instruction::mint_to(
            token_program.key,
            token_mint_info.key,
            recipient_token_account.key,
            &vault_pda,
            &[],
            claimable_amount,
        )?,
        &[
            token_mint_info.clone(),
            recipient_token_account.clone(),
            vault_pda_account.clone(),
            token_program.clone(),
        ],
        &[&[b"vault", &[vault_bump]]],
    )?;

    partnership.amount_unlocked = partnership.amount;
    partnership.is_fully_unlocked = true;
    partnership.serialize(&mut &mut partnership_release_info.data.borrow_mut()[..])?;

    state.total_supply = new_total_supply;
    state.serialize(&mut &mut program_state_info.data.borrow_mut()[..])?;

    log_msg!(
        "Partnership unlock successful: {} ZARIX to {}",
        claimable_amount / 1_000_000_000,
        recipient.key
    );

    Ok(())
}

/// Load and validate Partnership release
fn load_partnership_release(account: &AccountInfo) -> Result<PartnershipRelease, ProgramError> {
    let data_ref = account.data.borrow();
    if data_ref.len() < std::mem::size_of::<PartnershipRelease>() {
        solana_program::msg!(
            "Partnership release data too small: {} < {}",
            data_ref.len(),
            std::mem::size_of::<PartnershipRelease>()
        );
        return Err(ProgramError::InvalidAccountData);
    }

    let mut data_slice = &data_ref[..];
    let partnership = PartnershipRelease::deserialize(&mut data_slice)
        .map_err(|_| ProgramError::InvalidAccountData)?;

    if partnership.discriminator != PARTNERSHIP_RELEASE_DISCRIMINATOR {
        solana_program::msg!("Invalid partnership release discriminator");
        return Err(ProgramError::InvalidAccountData);
    }

    Ok(partnership)
}

/// Load and validate Treasury state (internal version)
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
