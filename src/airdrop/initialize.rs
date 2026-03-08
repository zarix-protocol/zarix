//! Initialize Airdrop Handler
//!
//! RESTRICTED: Only the program deployer can initialize the airdrop.
//! Ed25519 signature model - claims require backend signature.

use borsh::BorshSerialize;
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
    sysvar::{rent::Rent, SysvarSerialize},
};

use crate::constants::*;
use crate::log_msg;
use crate::state::*;
use crate::utils::*;

/// Initialize the Airdrop Program
///
/// RESTRICTED: Only the program deployer can initialize the airdrop.
/// The `authority` pubkey is the backend signing key that must sign all claims.
///
/// # Accounts
/// 0. `[signer]` Payer (must be program deployer)
/// 1. `[writable]` Airdrop state PDA
/// 2. `[]` Program state (to get token mint and verify deployer)
/// 3. `[]` System program
/// 4. `[]` Rent sysvar
/// 5. `[]` Clock sysvar
#[inline(never)]
pub fn initialize_airdrop(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    authority: Pubkey,
) -> ProgramResult {
    log_msg!("Instruction: Initialize Airdrop");

    let accounts_iter = &mut accounts.iter();
    let payer = next_account_info(accounts_iter)?;
    let airdrop_state_info = next_account_info(accounts_iter)?;
    let program_state_info = next_account_info(accounts_iter)?;
    let system_program = next_account_info(accounts_iter)?;
    let rent_info = next_account_info(accounts_iter)?;
    let clock_info = next_account_info(accounts_iter)?;

    require_signer(payer)?;
    require_system_program(system_program)?;
    require_clock_sysvar(clock_info)?;
    require_program_owner(program_state_info, program_id, "Program state")?;

    let state_minimal = load_program_state_minimal(program_state_info)?;

    // Only the deployer can initialize the airdrop and set the authority
    if state_minimal.deployer != *payer.key {
        solana_program::msg!("Only the program deployer can initialize airdrop");
        return Err(ProgramError::Custom(AIRDROP_ERR_NOT_DEPLOYER));
    }

    // Validate authority is not default (zero) pubkey
    if authority == Pubkey::default() {
        solana_program::msg!("Authority cannot be zero pubkey");
        return Err(ProgramError::InvalidArgument);
    }

    create_airdrop_account(
        program_id,
        payer,
        airdrop_state_info,
        system_program,
        rent_info,
        clock_info,
        state_minimal.token_mint,
        authority,
    )
}

/// Separate function to create airdrop account - prevents stack frame growth
#[inline(never)]
fn create_airdrop_account<'a>(
    program_id: &Pubkey,
    payer: &AccountInfo<'a>,
    airdrop_state_info: &AccountInfo<'a>,
    system_program: &AccountInfo<'a>,
    rent_info: &AccountInfo<'a>,
    clock_info: &AccountInfo<'a>,
    token_mint: Pubkey,
    authority: Pubkey,
) -> ProgramResult {
    let (airdrop_pda, airdrop_bump) = Pubkey::find_program_address(&[b"airdrop"], program_id);
    if airdrop_pda != *airdrop_state_info.key {
        solana_program::msg!("Invalid airdrop state PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    if airdrop_state_info.data_len() > 0 && airdrop_state_info.lamports() > 0 {
        let existing_data = airdrop_state_info.try_borrow_data()?;
        if existing_data.len() >= 8 && existing_data[0..8] == AIRDROP_STATE_DISCRIMINATOR {
            solana_program::msg!("Airdrop already initialized");
            return Err(ProgramError::AccountAlreadyInitialized);
        }
    }

    let rent = Rent::from_account_info(rent_info)?;
    let space = AirdropState::SERIALIZED_SIZE;
    let lamports = rent.minimum_balance(space);

    create_pda_account_safe(
        payer,
        airdrop_state_info,
        system_program,
        space as u64,
        lamports,
        program_id,
        &[b"airdrop", &[airdrop_bump]],
    )?;

    finalize_airdrop_state(airdrop_state_info, clock_info, token_mint, authority)
}

/// Final step to initialize airdrop state data
#[inline(never)]
fn finalize_airdrop_state(
    airdrop_state_info: &AccountInfo,
    clock_info: &AccountInfo,
    token_mint: Pubkey,
    authority: Pubkey,
) -> ProgramResult {
    let clock_data = clock_info.data.borrow();
    let clock = deserialize_clock(&clock_data)?;

    let end_timestamp = clock.unix_timestamp + AIRDROP_CLAIM_WINDOW_SECONDS;

    let airdrop_state = AirdropState {
        discriminator: AIRDROP_STATE_DISCRIMINATOR,
        is_initialized: true,
        is_active: true,
        is_finalized: false,
        authority,
        token_mint,
        total_allocation: AIRDROP_TOTAL_ALLOCATION,
        total_claimed: 0,
        total_claimants: 0,
        total_burned: 0,
        start_timestamp: clock.unix_timestamp,
        end_timestamp,
        created_at: clock.unix_timestamp,
        finalized_at: 0,
        _reserved: [0u8; 53],
    };

    airdrop_state.serialize(&mut &mut airdrop_state_info.data.borrow_mut()[..])?;

    log_msg!("Airdrop initialized successfully (Ed25519 Signed)");
    log_msg!("Authority: {}", authority);
    log_msg!("Token mint: {}", token_mint);
    log_msg!(
        "Total allocation: {} ZARIX",
        AIRDROP_TOTAL_ALLOCATION / 1_000_000_000
    );
    log_msg!("Claim window: {} days", AIRDROP_CLAIM_WINDOW_DAYS);
    log_msg!("Start: {}", clock.unix_timestamp);
    log_msg!("End: {}", end_timestamp);

    Ok(())
}
