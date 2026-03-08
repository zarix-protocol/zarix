//! Initialize Treasury Handler
//!
//! RESTRICTED: Only the program deployer can initialize the treasury.
//! The developer_address can be changed later via governance.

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

/// Initialize the Treasury Program
///
/// RESTRICTED: Only the program deployer can initialize treasury.
/// The developer_address can be changed later via governance.
///
/// # Accounts
/// 0. `[signer]` Payer (must be program deployer)
/// 1. `[writable]` Treasury state PDA
/// 2. `[]` Program state (to get token mint)
/// 3. `[]` System program
/// 4. `[]` Rent sysvar
/// 5. `[]` Clock sysvar
#[inline(never)]
pub fn initialize_treasury(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    developer_address: Pubkey,
) -> ProgramResult {
    log_msg!("Instruction: Initialize Treasury (Deployer-Restricted)");

    let accounts_iter = &mut accounts.iter();
    let payer = next_account_info(accounts_iter)?; // Anyone can be payer
    let treasury_state_info = next_account_info(accounts_iter)?;
    let program_state_info = next_account_info(accounts_iter)?;
    let system_program = next_account_info(accounts_iter)?;
    let rent_info = next_account_info(accounts_iter)?;
    let clock_info = next_account_info(accounts_iter)?;

    require_signer(payer)?;
    require_system_program(system_program)?;
    require_clock_sysvar(clock_info)?;
    require_program_owner(program_state_info, program_id, "Program state")?;

    let state_minimal = load_program_state_minimal(program_state_info)?;

    // Only the deployer can initialize the treasury and set the developer address
    if state_minimal.deployer != *payer.key {
        solana_program::msg!("Only the program deployer can initialize treasury");
        return Err(ProgramError::Custom(AIRDROP_ERR_NOT_DEPLOYER));
    }

    if developer_address == Pubkey::default() {
        solana_program::msg!("Developer address cannot be default pubkey");
        return Err(ProgramError::InvalidArgument);
    }

    create_treasury_account(
        program_id,
        payer,
        treasury_state_info,
        system_program,
        rent_info,
        clock_info,
        developer_address,
        state_minimal.token_mint,
    )
}

/// Separate function to create treasury account - prevents stack frame growth
#[inline(never)]
fn create_treasury_account<'a>(
    program_id: &Pubkey,
    deployer: &AccountInfo<'a>,
    treasury_state_info: &AccountInfo<'a>,
    system_program: &AccountInfo<'a>,
    rent_info: &AccountInfo<'a>,
    clock_info: &AccountInfo<'a>,
    developer_address: Pubkey,
    token_mint: Pubkey,
) -> ProgramResult {
    let (treasury_pda, treasury_bump) = Pubkey::find_program_address(&[b"treasury"], program_id);
    if treasury_pda != *treasury_state_info.key {
        solana_program::msg!("Invalid treasury state PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    if treasury_state_info.data_len() > 0 && treasury_state_info.lamports() > 0 {
        let existing_data = treasury_state_info.try_borrow_data()?;
        if existing_data.len() >= 8 && existing_data[0..8] == TREASURY_STATE_DISCRIMINATOR {
            solana_program::msg!("Treasury already initialized");
            return Err(ProgramError::AccountAlreadyInitialized);
        }
    }

    let rent = Rent::from_account_info(rent_info)?;
    let space = std::mem::size_of::<TreasuryState>();
    let lamports = rent.minimum_balance(space);

    create_pda_account_safe(
        deployer,
        treasury_state_info,
        system_program,
        space as u64,
        lamports,
        program_id,
        &[b"treasury", &[treasury_bump]],
    )?;

    finalize_treasury_state(
        program_id,
        treasury_state_info,
        clock_info,
        developer_address,
        token_mint,
    )
}

/// Final step to initialize treasury state data
#[inline(never)]
fn finalize_treasury_state(
    program_id: &Pubkey,
    treasury_state_info: &AccountInfo,
    clock_info: &AccountInfo,
    developer_address: Pubkey,
    token_mint: Pubkey,
) -> ProgramResult {
    let clock_data = clock_info.data.borrow();
    let clock = deserialize_clock(&clock_data)?;

    let treasury_state = TreasuryState {
        discriminator: TREASURY_STATE_DISCRIMINATOR,
        program_id: *program_id,
        token_mint,
        is_initialized: true,

        ecosystem_dev_total_budget: TREASURY_ECOSYSTEM_DEV_BUDGET,
        ecosystem_dev_total_claimed: 0,
        ecosystem_dev_monthly_cap: TREASURY_DEFAULT_MONTHLY_CAP,
        ecosystem_dev_min_cap: TREASURY_MIN_MONTHLY_CAP,
        ecosystem_dev_max_cap: TREASURY_MAX_MONTHLY_CAP,
        developer_address,
        last_ecosystem_dev_claim_timestamp: clock.unix_timestamp,
        ecosystem_dev_months_claimed: 0,
        ecosystem_dev_paused: false,

        partnership_total_budget: TREASURY_PARTNERSHIP_BUDGET,
        partnership_total_released: 0,
        partnership_count: 0,

        genesis_timestamp: clock.unix_timestamp,
        _reserved: [0u8; 64],
    };

    treasury_state.serialize(&mut &mut treasury_state_info.data.borrow_mut()[..])?;

    log_msg!("Treasury initialized successfully");
    log_msg!("Developer address: {}", developer_address);
    log_msg!(
        "Ecosystem Development Fund budget: {} ZARIX",
        TREASURY_ECOSYSTEM_DEV_BUDGET / 1_000_000_000
    );
    log_msg!(
        "Partnership budget: {} ZARIX",
        TREASURY_PARTNERSHIP_BUDGET / 1_000_000_000
    );
    log_msg!(
        "Default monthly cap: {} ZARIX",
        TREASURY_DEFAULT_MONTHLY_CAP / 1_000_000_000
    );

    Ok(())
}
