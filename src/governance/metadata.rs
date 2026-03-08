//! Token Metadata Handler
//!
//! Only the deployer can create token metadata (one-time operation).

use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program::invoke_signed,
    program_error::ProgramError,
    pubkey::Pubkey,
};

use crate::constants::*;
use crate::log_msg;
use crate::utils::*;

/// Create token metadata via Metaplex
#[inline(never)]
pub fn create_token_metadata(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    name: String,
    symbol: String,
    uri: String,
) -> ProgramResult {
    log_msg!("Instruction: CreateTokenMetadata (Permissionless)");

    if name != "ZARIX" || symbol != "ZARIX" {
        solana_program::msg!("Token name and symbol must be ZARIX");
        return Err(ProgramError::InvalidArgument);
    }

    log_msg!("Name: {}, Symbol: {}", name, symbol);

    let accounts_iter = &mut accounts.iter();
    let payer = next_account_info(accounts_iter)?; // Anyone can be payer
    let program_state_info = next_account_info(accounts_iter)?;
    let token_mint = next_account_info(accounts_iter)?;
    let metadata_account = next_account_info(accounts_iter)?;
    let vault_pda = next_account_info(accounts_iter)?;
    let system_program = next_account_info(accounts_iter)?;
    let rent_sysvar = next_account_info(accounts_iter)?;
    let metaplex_program = next_account_info(accounts_iter)?;

    if !payer.is_signer {
        solana_program::msg!("Payer must sign");
        return Err(ProgramError::MissingRequiredSignature);
    }

    let state = load_program_state_checked(program_state_info, program_id)?;

    if state.deployer != *payer.key {
        solana_program::msg!("Only deployer can create token metadata");
        return Err(ProgramError::Custom(200));
    }

    let (expected_vault, vault_bump) = Pubkey::find_program_address(&[b"vault"], program_id);
    if expected_vault != *vault_pda.key {
        solana_program::msg!("Invalid vault PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    if *metaplex_program.key != METAPLEX_TOKEN_METADATA_PROGRAM_ID {
        solana_program::msg!("Invalid Metaplex program");
        return Err(ProgramError::IncorrectProgramId);
    }

    let mut instruction_data =
        Vec::with_capacity(1 + 4 + name.len() + 4 + symbol.len() + 4 + uri.len() + 50);

    instruction_data.push(33); // CreateMetadataAccountV3 discriminator

    instruction_data.extend_from_slice(&(name.len() as u32).to_le_bytes());
    instruction_data.extend_from_slice(name.as_bytes());

    instruction_data.extend_from_slice(&(symbol.len() as u32).to_le_bytes());
    instruction_data.extend_from_slice(symbol.as_bytes());

    instruction_data.extend_from_slice(&(uri.len() as u32).to_le_bytes());
    instruction_data.extend_from_slice(uri.as_bytes());

    instruction_data.extend_from_slice(&0u16.to_le_bytes());
    instruction_data.push(0); // creators
    instruction_data.push(0); // collection
    instruction_data.push(0); // uses
    instruction_data.push(0); // is_mutable (immutable - permanent token identity)
    instruction_data.push(0); // collection_details

    let accounts_meta = vec![
        solana_program::instruction::AccountMeta::new(*metadata_account.key, false),
        solana_program::instruction::AccountMeta::new_readonly(*token_mint.key, false),
        solana_program::instruction::AccountMeta::new_readonly(*vault_pda.key, true),
        solana_program::instruction::AccountMeta::new(*payer.key, true),
        solana_program::instruction::AccountMeta::new_readonly(*payer.key, false),
        solana_program::instruction::AccountMeta::new_readonly(*system_program.key, false),
        solana_program::instruction::AccountMeta::new_readonly(*rent_sysvar.key, false),
    ];

    let create_metadata_ix = solana_program::instruction::Instruction {
        program_id: METAPLEX_TOKEN_METADATA_PROGRAM_ID,
        accounts: accounts_meta,
        data: instruction_data,
    };

    let vault_seeds = &[b"vault".as_ref(), &[vault_bump]];

    invoke_signed(
        &create_metadata_ix,
        &[
            metadata_account.clone(),
            token_mint.clone(),
            vault_pda.clone(),
            payer.clone(),
            system_program.clone(),
            rent_sysvar.clone(),
            metaplex_program.clone(),
        ],
        &[vault_seeds],
    )?;

    log_msg!("Token metadata created: {} ({})", name, symbol);

    Ok(())
}
