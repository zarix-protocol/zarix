//! Finalize Airdrop Handler
//!
//! After the claim window ends (90 days), anyone can finalize the airdrop.
//! Unclaimed tokens are never minted (effectively burned).
//! This is 100% permissionless.

use borsh::BorshSerialize;
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
};

use crate::constants::*;
use crate::log_msg;
use crate::state::*;
use crate::utils::*;

/// Finalize airdrop and record unclaimed tokens as burned
///
/// PERMISSIONLESS: Anyone can finalize after claim window ends.
/// Unclaimed tokens are never minted (effectively burned).
///
/// # Accounts
/// 0. `[signer]` Payer
/// 1. `[writable]` Airdrop state PDA
/// 2. `[]` Clock sysvar
#[inline(never)]
pub fn finalize_and_burn_unclaimed(program_id: &Pubkey, accounts: &[AccountInfo]) -> ProgramResult {
    log_msg!("Instruction: Finalize Airdrop");

    let accounts_iter = &mut accounts.iter();
    let payer = next_account_info(accounts_iter)?;
    let airdrop_state_info = next_account_info(accounts_iter)?;
    let clock_info = next_account_info(accounts_iter)?;

    require_signer(payer)?;
    require_clock_sysvar(clock_info)?;
    require_program_owner(airdrop_state_info, program_id, "Airdrop state")?;

    let mut airdrop_state = load_airdrop_state(airdrop_state_info)?;

    if !airdrop_state.is_initialized {
        solana_program::msg!("Airdrop not initialized");
        return Err(ProgramError::Custom(300));
    }

    if airdrop_state.is_finalized {
        solana_program::msg!("Airdrop already finalized");
        return Err(ProgramError::Custom(309));
    }

    let clock_data = clock_info.data.borrow();
    let clock = deserialize_clock(&clock_data)?;
    drop(clock_data);

    // Can only finalize after claim window ends
    if clock.unix_timestamp <= airdrop_state.end_timestamp {
        let remaining = airdrop_state.end_timestamp - clock.unix_timestamp;
        solana_program::msg!("Claim window still active. {} seconds remaining", remaining);
        return Err(ProgramError::Custom(307));
    }

    // Calculate unclaimed (burned) tokens
    let unclaimed = airdrop_state
        .total_allocation
        .saturating_sub(airdrop_state.total_claimed);

    // Mark as finalized
    airdrop_state.is_finalized = true;
    airdrop_state.is_active = false;
    airdrop_state.total_burned = unclaimed;
    airdrop_state.finalized_at = clock.unix_timestamp;

    airdrop_state.serialize(&mut &mut airdrop_state_info.data.borrow_mut()[..])?;

    log_msg!("Airdrop finalized successfully");
    log_msg!(
        "Total claimed: {} ZARIX",
        airdrop_state.total_claimed / 1_000_000_000
    );
    log_msg!("Total claimants: {}", airdrop_state.total_claimants);
    log_msg!("Unclaimed (burned): {} ZARIX", unclaimed / 1_000_000_000);

    Ok(())
}

/// Load airdrop state from account
fn load_airdrop_state(account: &AccountInfo) -> Result<AirdropState, ProgramError> {
    let data = account.try_borrow_data()?;
    if data.len() < AirdropState::SERIALIZED_SIZE {
        return Err(ProgramError::InvalidAccountData);
    }
    if data[0..8] != AIRDROP_STATE_DISCRIMINATOR {
        return Err(ProgramError::InvalidAccountData);
    }

    use borsh::BorshDeserialize;
    AirdropState::try_from_slice(&data).map_err(|_| ProgramError::InvalidAccountData)
}
