//! Airdrop Admin Functions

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

/// Toggle airdrop active status
///
/// Requires governance-level voting power to prevent unauthorized toggling.
///
/// # Accounts
/// 0. `[signer]` Caller
/// 1. `[writable]` Airdrop state PDA
/// 2. `[]` Clock sysvar
/// 3. `[]` Program state PDA
/// 4. `[]` User account PDA
#[inline(never)]
pub fn toggle_airdrop_active(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    is_active: bool,
) -> ProgramResult {
    log_msg!("Instruction: Toggle Airdrop Active");

    let accounts_iter = &mut accounts.iter();
    let caller = next_account_info(accounts_iter)?;
    let airdrop_state_info = next_account_info(accounts_iter)?;
    let clock_info = next_account_info(accounts_iter)?;
    let program_state_info = next_account_info(accounts_iter)?;
    let user_account_info = next_account_info(accounts_iter)?;

    require_signer(caller)?;
    require_clock_sysvar(clock_info)?;
    require_program_owner(airdrop_state_info, program_id, "Airdrop state")?;
    require_program_owner(program_state_info, program_id, "Program state")?;
    require_program_owner(user_account_info, program_id, "User account")?;

    // Verify program state PDA
    let (state_pda, _) = Pubkey::find_program_address(&[b"state"], program_id);
    if state_pda != *program_state_info.key {
        solana_program::msg!("Invalid program state PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    // Verify user account PDA belongs to caller
    let (user_pda, _) = Pubkey::find_program_address(&[b"user", caller.key.as_ref()], program_id);
    if user_pda != *user_account_info.key {
        solana_program::msg!("Invalid user account PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    // Load program state for voting power threshold
    let state = load_program_state_checked(program_state_info, program_id)?;

    // Load user account and check voting power
    let user_data = user_account_info.try_borrow_data()?;
    if user_data.len() < UserAccount::SERIALIZED_SIZE {
        solana_program::msg!("User account too small, caller has no stake");
        return Err(ProgramError::Custom(310));
    }
    if user_data[0..8] != USER_ACCOUNT_DISCRIMINATOR {
        solana_program::msg!("Invalid user account discriminator");
        return Err(ProgramError::InvalidAccountData);
    }
    use borsh::BorshDeserialize;
    let user_account =
        UserAccount::try_from_slice(&user_data).map_err(|_| ProgramError::InvalidAccountData)?;
    drop(user_data);

    if user_account.owner != *caller.key {
        solana_program::msg!("User account owner mismatch");
        return Err(ProgramError::InvalidAccountData);
    }

    // Require minimum voting power to propose (governance-level access)
    if user_account.voting_power < state.min_voting_power_to_propose {
        solana_program::msg!(
            "Insufficient voting power: {} < {} required",
            user_account.voting_power,
            state.min_voting_power_to_propose
        );
        return Err(ProgramError::Custom(310));
    }

    let mut airdrop_state = load_airdrop_state(airdrop_state_info)?;

    if !airdrop_state.is_initialized {
        solana_program::msg!("Airdrop not initialized");
        return Err(ProgramError::Custom(300));
    }

    if airdrop_state.total_claimants > 0 {
        solana_program::msg!("Cannot toggle after claims started");
        return Err(ProgramError::Custom(308));
    }

    if airdrop_state.is_finalized {
        solana_program::msg!("Airdrop already finalized");
        return Err(ProgramError::Custom(309));
    }

    airdrop_state.is_active = is_active;
    airdrop_state.serialize(&mut &mut airdrop_state_info.data.borrow_mut()[..])?;

    log_msg!("Airdrop active status: {}", is_active);

    Ok(())
}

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
