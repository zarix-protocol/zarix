//! Claim Ecosystem Development Fund Monthly Allocation
//!
//! Allows the developer to claim their monthly allocation within the current cap.
//! Tokens are minted on-demand from the unminted treasury.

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

/// Claim monthly ecosystem development fund allocation
#[inline(never)]
pub fn claim_ecosystem_dev_fund(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    amount: u64,
) -> ProgramResult {
    log_msg!("Instruction: ClaimEcosystemDevFund");

    let accounts_iter = &mut accounts.iter();
    let developer = next_account_info(accounts_iter)?;
    let treasury_state_info = next_account_info(accounts_iter)?;
    let program_state_info = next_account_info(accounts_iter)?;
    let token_mint_info = next_account_info(accounts_iter)?;
    let developer_token_account = next_account_info(accounts_iter)?;
    let vault_pda_account = next_account_info(accounts_iter)?;
    let token_program = next_account_info(accounts_iter)?;
    let clock_info = next_account_info(accounts_iter)?;

    require_signer(developer)?;
    require_token_program(token_program)?;
    require_clock_sysvar(clock_info)?;
    require_program_owner(treasury_state_info, program_id, "Treasury state")?;
    require_program_owner(program_state_info, program_id, "Program state")?;

    let mut treasury = load_treasury_state(treasury_state_info)?;

    if treasury.developer_address != *developer.key {
        solana_program::msg!(
            "Unauthorized: expected developer {}, got {}",
            treasury.developer_address,
            developer.key
        );
        return Err(ProgramError::Custom(201));
    }

    if treasury.ecosystem_dev_paused {
        solana_program::msg!("Ecosystem Development Fund releases are paused by governance");
        return Err(ProgramError::Custom(202));
    }

    if amount > treasury.ecosystem_dev_monthly_cap {
        solana_program::msg!(
            "Amount {} exceeds monthly cap {}",
            amount,
            treasury.ecosystem_dev_monthly_cap
        );
        return Err(ProgramError::Custom(203));
    }

    if amount == 0 {
        solana_program::msg!("Claim amount must be greater than 0");
        return Err(ProgramError::InvalidArgument);
    }

    let remaining_budget = treasury
        .ecosystem_dev_total_budget
        .saturating_sub(treasury.ecosystem_dev_total_claimed);
    if amount > remaining_budget {
        solana_program::msg!(
            "Amount {} exceeds remaining budget {}",
            amount,
            remaining_budget
        );
        return Err(ProgramError::Custom(204));
    }

    let clock_data = clock_info.data.borrow();
    let clock = deserialize_clock(&clock_data)?;
    let current_time = clock.unix_timestamp;

    let time_since_last_claim = current_time - treasury.last_ecosystem_dev_claim_timestamp;
    if time_since_last_claim < TREASURY_CLAIM_INTERVAL_SECONDS {
        let remaining_time = TREASURY_CLAIM_INTERVAL_SECONDS - time_since_last_claim;
        solana_program::msg!(
            "Must wait {} more seconds before next claim",
            remaining_time
        );
        return Err(ProgramError::Custom(205));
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

    let dev_token_acc = unpack_token_account_checked(developer_token_account, "Developer token")?;
    if dev_token_acc.owner != *developer.key {
        solana_program::msg!("Developer token account not owned by developer");
        return Err(ProgramError::InvalidAccountData);
    }
    if dev_token_acc.mint != treasury.token_mint {
        solana_program::msg!("Developer token account mint mismatch");
        return Err(ProgramError::InvalidAccountData);
    }

    let mut state = load_program_state_checked(program_state_info, program_id)?;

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

    log_msg!("Minting {} ZARIX to developer", amount / 1_000_000_000);

    invoke_signed(
        &spl_token::instruction::mint_to(
            token_program.key,
            token_mint_info.key,
            developer_token_account.key,
            &vault_pda,
            &[],
            amount,
        )?,
        &[
            token_mint_info.clone(),
            developer_token_account.clone(),
            vault_pda_account.clone(),
            token_program.clone(),
        ],
        &[&[b"vault", &[vault_bump]]],
    )?;

    treasury.ecosystem_dev_total_claimed = treasury
        .ecosystem_dev_total_claimed
        .checked_add(amount)
        .ok_or(ProgramError::InvalidAccountData)?;
    treasury.last_ecosystem_dev_claim_timestamp = current_time;
    treasury.ecosystem_dev_months_claimed = treasury
        .ecosystem_dev_months_claimed
        .checked_add(1)
        .ok_or(ProgramError::InvalidAccountData)?;

    treasury.serialize(&mut &mut treasury_state_info.data.borrow_mut()[..])?;

    state.total_supply = new_total_supply;
    state.serialize(&mut &mut program_state_info.data.borrow_mut()[..])?;

    log_msg!(
        "Ecosystem Development Fund claim successful: {} ZARIX minted to {}",
        amount / 1_000_000_000,
        developer.key
    );
    log_msg!(
        "Total claimed: {} / {} ZARIX",
        treasury.ecosystem_dev_total_claimed / 1_000_000_000,
        treasury.ecosystem_dev_total_budget / 1_000_000_000
    );
    log_msg!("Months claimed: {}", treasury.ecosystem_dev_months_claimed);

    Ok(())
}

/// Load and validate Treasury state
fn load_treasury_state(account: &AccountInfo) -> Result<TreasuryState, ProgramError> {
    let data_ref = account.data.borrow();
    if data_ref.len() < std::mem::size_of::<TreasuryState>() {
        solana_program::msg!(
            "Treasury state data too small: {} < {}",
            data_ref.len(),
            std::mem::size_of::<TreasuryState>()
        );
        return Err(ProgramError::InvalidAccountData);
    }

    let mut data_slice = &data_ref[..];
    let treasury = TreasuryState::deserialize(&mut data_slice)
        .map_err(|_| ProgramError::InvalidAccountData)?;

    if treasury.discriminator != TREASURY_STATE_DISCRIMINATOR {
        solana_program::msg!("Invalid treasury state discriminator");
        return Err(ProgramError::InvalidAccountData);
    }

    if !treasury.is_initialized {
        solana_program::msg!("Treasury not initialized");
        return Err(ProgramError::UninitializedAccount);
    }

    Ok(treasury)
}
