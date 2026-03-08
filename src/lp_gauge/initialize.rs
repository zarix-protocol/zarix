//! Initialize LP Gauge Handler
//!
//! ZARIX is 100% DECENTRALIZED - Anyone can initialize LP gauges
//! after governance approval (AddLPGauge proposal).
//! No deployer restriction - true permissionless operation.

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

/// Initialize a new LP Gauge for a pool
///
/// PERMISSIONLESS: Anyone can initialize an LP gauge after governance
/// has approved the pool_mint via AddLPGauge proposal.
///
/// This is 100% decentralized - no deployer check required.
/// The caller pays for account creation rent.
#[inline(never)]
pub fn initialize_lp_gauge(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    pool_mint: Pubkey,
) -> ProgramResult {
    log_msg!("Instruction: InitializeLPGauge for pool {:?}", pool_mint);

    let accounts_iter = &mut accounts.iter();
    let payer = next_account_info(accounts_iter)?; // Anyone can be payer
    let lp_gauge_info = next_account_info(accounts_iter)?;
    let program_state_info = next_account_info(accounts_iter)?;
    let system_program = next_account_info(accounts_iter)?;
    let rent_info = next_account_info(accounts_iter)?;
    let clock_info = next_account_info(accounts_iter)?;

    require_signer(payer)?;
    require_system_program(system_program)?;
    require_clock_sysvar(clock_info)?;
    require_program_owner(program_state_info, program_id, "Program state")?;

    // Check governance authorization - NO deployer check!
    // Anyone can initialize after governance approves the pool_mint
    let gauge_check = check_gauge_authorization(program_state_info, &pool_mint, program_id)?;

    if !gauge_check.is_gauge_authorized {
        solana_program::msg!("═══════════════════════════════════════════════════════════════");
        solana_program::msg!("LP gauge pool_mint not authorized by governance");
        solana_program::msg!("═══════════════════════════════════════════════════════════════");
        solana_program::msg!("To authorize this LP gauge:");
        solana_program::msg!("1. Submit governance proposal: AddLPGauge {{ pool_mint }}");
        solana_program::msg!("2. Community votes on the proposal");
        solana_program::msg!("3. Execute after timelock period");
        solana_program::msg!("4. Then anyone can call InitializeLPGauge");
        solana_program::msg!("═══════════════════════════════════════════════════════════════");
        return Err(ProgramError::Custom(250));
    }

    create_gauge_account(
        program_id,
        payer,
        lp_gauge_info,
        system_program,
        rent_info,
        clock_info,
        pool_mint,
    )
}

/// Separate function to create gauge account - prevents stack frame growth
#[inline(never)]
fn create_gauge_account<'a>(
    program_id: &Pubkey,
    admin: &AccountInfo<'a>,
    lp_gauge_info: &AccountInfo<'a>,
    system_program: &AccountInfo<'a>,
    rent_info: &AccountInfo<'a>,
    clock_info: &AccountInfo<'a>,
    pool_mint: Pubkey,
) -> ProgramResult {
    let (gauge_pda, gauge_bump) =
        Pubkey::find_program_address(&[b"lp_gauge", pool_mint.as_ref()], program_id);
    if gauge_pda != *lp_gauge_info.key {
        solana_program::msg!("Invalid LP gauge PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    let rent = Rent::from_account_info(rent_info)?;
    let space = std::mem::size_of::<LPGaugeState>();
    let lamports = rent.minimum_balance(space);

    create_pda_account_safe(
        admin,
        lp_gauge_info,
        system_program,
        space as u64,
        lamports,
        program_id,
        &[b"lp_gauge", pool_mint.as_ref(), &[gauge_bump]],
    )?;

    let clock_data = clock_info.data.borrow();
    let clock = deserialize_clock(&clock_data)?;

    let gauge_state = LPGaugeState {
        discriminator: LP_GAUGE_DISCRIMINATOR,
        pool_mint,
        total_lp_staked: 0,
        total_weighted_lp: 0,
        daily_allocation: LP_DAILY_ALLOCATION,
        last_distribution_timestamp: clock.unix_timestamp,
        is_active: true,
        _reserved: [0u8; 47],
    };

    gauge_state.serialize(&mut &mut lp_gauge_info.data.borrow_mut()[..])?;

    log_msg!("LP Gauge initialized for pool: {:?}", pool_mint);

    Ok(())
}
