//! Claim Airdrop Handler
//!
//! Users claim their airdrop allocation.
//! Claims require a valid Ed25519 signature from the backend authority.
//! Tokens are minted on-demand to the claimer's wallet.

use borsh::BorshSerialize;
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program::invoke_signed,
    program_error::ProgramError,
    pubkey::Pubkey,
    sysvar::{rent::Rent, SysvarSerialize},
};

use crate::constants::*;
use crate::log_msg;
use crate::state::*;
use crate::utils::*;

/// Ed25519 precompile program ID
const ED25519_PROGRAM_ID: Pubkey =
    solana_program::pubkey!("Ed25519SigVerify111111111111111111111111111");

/// Solana Instructions sysvar ID
const INSTRUCTIONS_SYSVAR_ID: Pubkey =
    solana_program::pubkey!("Sysvar1nstructions1111111111111111111111111");

/// Claim airdrop tokens
///
/// Requires a valid Ed25519 signature from the airdrop authority.
/// The transaction must include an Ed25519 verify instruction BEFORE this one.
///
/// # Accounts
/// 0. `[signer]` Claimer
/// 1. `[writable]` Airdrop state PDA
/// 2. `[writable]` Claim record PDA
/// 3. `[writable]` Token mint
/// 4. `[writable]` Claimer's token account
/// 5. `[]` Vault PDA (mint authority)
/// 6. `[writable]` Program state PDA (for total_supply tracking)
/// 7. `[]` Token program
/// 8. `[]` System program
/// 9. `[]` Rent sysvar
/// 10. `[]` Clock sysvar
/// 11. `[]` Instructions sysvar
#[inline(never)]
pub fn claim_airdrop(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    tier: u8,
    amount: u64,
    signature: [u8; 64],
    expiry_ts: i64,
) -> ProgramResult {
    log_msg!("Instruction: Claim Airdrop (Ed25519 Signed)");

    let accounts_iter = &mut accounts.iter();
    let claimer = next_account_info(accounts_iter)?;
    let airdrop_state_info = next_account_info(accounts_iter)?;
    let claim_record_info = next_account_info(accounts_iter)?;
    let token_mint_info = next_account_info(accounts_iter)?;
    let claimer_token_account = next_account_info(accounts_iter)?;
    let vault_pda_info = next_account_info(accounts_iter)?;
    let program_state_info = next_account_info(accounts_iter)?;
    let token_program = next_account_info(accounts_iter)?;
    let system_program = next_account_info(accounts_iter)?;
    let rent_info = next_account_info(accounts_iter)?;
    let clock_info = next_account_info(accounts_iter)?;
    let instructions_sysvar = next_account_info(accounts_iter)?;

    require_signer(claimer)?;
    require_token_program(token_program)?;
    require_system_program(system_program)?;
    require_clock_sysvar(clock_info)?;
    require_program_owner(airdrop_state_info, program_id, "Airdrop state")?;
    require_program_owner(program_state_info, program_id, "Program state")?;

    // Validate instructions sysvar
    if *instructions_sysvar.key != INSTRUCTIONS_SYSVAR_ID {
        solana_program::msg!("Invalid instructions sysvar");
        return Err(ProgramError::InvalidAccountData);
    }

    // Validate program state PDA
    let (state_pda, _state_bump) = Pubkey::find_program_address(&[b"state"], program_id);
    if state_pda != *program_state_info.key {
        solana_program::msg!("Invalid program state PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    // Load and validate airdrop state
    let mut airdrop_state = load_airdrop_state(airdrop_state_info)?;

    if !airdrop_state.is_initialized {
        solana_program::msg!("Airdrop not initialized");
        return Err(ProgramError::Custom(300));
    }

    if !airdrop_state.is_active {
        solana_program::msg!("Airdrop not active");
        return Err(ProgramError::Custom(301));
    }

    let clock_data = clock_info.data.borrow();
    let clock = deserialize_clock(&clock_data)?;
    drop(clock_data);

    if clock.unix_timestamp > airdrop_state.end_timestamp {
        solana_program::msg!("Claim window ended");
        return Err(ProgramError::Custom(302));
    }

    // Verify claim record PDA
    let (claim_pda, claim_bump) = Pubkey::find_program_address(
        &[
            b"claim",
            airdrop_state_info.key.as_ref(),
            claimer.key.as_ref(),
        ],
        program_id,
    );
    if claim_pda != *claim_record_info.key {
        solana_program::msg!("Invalid claim record PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    // Check if already claimed
    if claim_record_info.data_len() > 0 && claim_record_info.lamports() > 0 {
        let existing_data = claim_record_info.try_borrow_data()?;
        if existing_data.len() >= 8 && existing_data[0..8] == CLAIM_RECORD_DISCRIMINATOR {
            solana_program::msg!("Already claimed");
            return Err(ProgramError::Custom(303));
        }
    }

    // Validate tier
    if !(1..=4).contains(&tier) {
        solana_program::msg!("Invalid tier: must be 1-4");
        return Err(ProgramError::Custom(305));
    }

    // Validate amount matches tier
    let expected_amount = match tier {
        1 => AIRDROP_TIER_1_REWARD,
        2 => AIRDROP_TIER_2_REWARD,
        3 => AIRDROP_TIER_3_REWARD,
        4 => AIRDROP_TIER_4_REWARD,
        _ => return Err(ProgramError::Custom(305)),
    };
    if amount != expected_amount {
        solana_program::msg!(
            "Amount mismatch for tier {}: expected {}",
            tier,
            expected_amount
        );
        return Err(ProgramError::Custom(305));
    }

    // =========================================================================
    // ED25519 SIGNATURE VERIFICATION
    // =========================================================================
    // Verify signature expiry
    if clock.unix_timestamp > expiry_ts {
        solana_program::msg!(
            "Signature expired: now={} > expiry={}",
            clock.unix_timestamp,
            expiry_ts
        );
        return Err(ProgramError::Custom(AIRDROP_ERR_SIGNATURE_EXPIRED));
    }

    // Verify that the backend authority signed:
    // [program_id(32) + claimer_pubkey(32) + tier(1) + amount(8) + expiry_ts(8)] = 81 bytes
    verify_ed25519_signature(
        instructions_sysvar,
        &airdrop_state.authority,
        program_id,
        claimer.key,
        tier,
        amount,
        expiry_ts,
        &signature,
    )?;
    log_msg!("Ed25519 signature verified successfully");

    // Check allocation remaining
    if airdrop_state.total_claimed + amount > airdrop_state.total_allocation {
        solana_program::msg!("Allocation exhausted");
        return Err(ProgramError::Custom(306));
    }

    // Create claim record (safe against pre-funding griefing)
    let rent = Rent::from_account_info(rent_info)?;
    let space = ClaimRecord::SERIALIZED_SIZE;
    let lamports = rent.minimum_balance(space);

    create_pda_account_safe(
        claimer,
        claim_record_info,
        system_program,
        space as u64,
        lamports,
        program_id,
        &[
            b"claim",
            airdrop_state_info.key.as_ref(),
            claimer.key.as_ref(),
            &[claim_bump],
        ],
    )?;

    // Save claim record
    let claim_record = ClaimRecord {
        discriminator: CLAIM_RECORD_DISCRIMINATOR,
        claimer: *claimer.key,
        tier,
        amount,
        claimed_at: clock.unix_timestamp,
        _reserved: [0u8; 39],
    };
    claim_record.serialize(&mut &mut claim_record_info.data.borrow_mut()[..])?;

    // Validate vault PDA
    let (vault_pda, vault_bump) = Pubkey::find_program_address(&[b"vault"], program_id);
    if vault_pda != *vault_pda_info.key {
        solana_program::msg!("Invalid vault PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    // Load program state and validate claimer token account
    let mut program_state = load_program_state_checked(program_state_info, program_id)?;

    // Honor global pause for emergency stop on airdrop claims.
    // Allows governance to halt claims if backend signing key is compromised.
    if program_state.is_paused {
        solana_program::msg!("Program is paused, airdrop claims halted");
        return Err(ProgramError::Custom(100));
    }

    let _ = validate_token_account(
        claimer_token_account,
        claimer.key,
        &program_state.token_mint,
        "Claimer",
    )?;

    // Check supply cap BEFORE minting (defense-in-depth)
    let new_total_supply = program_state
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

    // Mint tokens to claimer
    invoke_signed(
        &spl_token::instruction::mint_to(
            token_program.key,
            token_mint_info.key,
            claimer_token_account.key,
            &vault_pda,
            &[],
            amount,
        )?,
        &[
            token_mint_info.clone(),
            claimer_token_account.clone(),
            vault_pda_info.clone(),
            token_program.clone(),
        ],
        &[&[b"vault", &[vault_bump]]],
    )?;

    // Update program state total_supply
    program_state.total_supply = new_total_supply;
    program_state.serialize(&mut &mut program_state_info.data.borrow_mut()[..])?;
    log_msg!("New total supply: {}", new_total_supply);

    // Update airdrop state
    airdrop_state.total_claimed = airdrop_state
        .total_claimed
        .checked_add(amount)
        .ok_or(ProgramError::InvalidAccountData)?;
    airdrop_state.total_claimants = airdrop_state
        .total_claimants
        .checked_add(1)
        .ok_or(ProgramError::InvalidAccountData)?;
    airdrop_state.serialize(&mut &mut airdrop_state_info.data.borrow_mut()[..])?;

    log_msg!("Airdrop claimed successfully");
    log_msg!("Claimer: {}", claimer.key);
    log_msg!("Tier: {}", tier);
    log_msg!("Amount: {} ZARIX", amount / 1_000_000_000);

    Ok(())
}

/// Verify Ed25519 signature by checking the instructions sysvar for a matching
/// Ed25519 precompile verification instruction.
///
/// The Ed25519 precompile instruction data layout:
/// - Byte 0:    num_signatures (u8)
/// - Byte 1:    padding (u8, must be 0)
/// - For each signature (112 bytes per entry):
///   - Bytes 0-1:   signature offset (u16 LE)
///   - Bytes 2-3:   signature instruction index (u16 LE, 0xFFFF = same instruction)
///   - Bytes 4-5:   public key offset (u16 LE)
///   - Bytes 6-7:   public key instruction index (u16 LE, 0xFFFF = same instruction)
///   - Bytes 8-9:   message data offset (u16 LE)
///   - Bytes 10-11: message data size (u16 LE)
///   - Bytes 12-13: message instruction index (u16 LE, 0xFFFF = same instruction)
///   - Byte 14:     padding (u8, must be 0)
/// - Then the actual data: signature (64 bytes), public key (32 bytes), message (N bytes)
#[inline(never)]
fn verify_ed25519_signature(
    instructions_sysvar: &AccountInfo,
    authority: &Pubkey,
    program_id: &Pubkey,
    claimer: &Pubkey,
    tier: u8,
    amount: u64,
    expiry_ts: i64,
    signature: &[u8; 64],
) -> ProgramResult {
    // Build the expected message with domain separation:
    // [program_id(32) + claimer_pubkey(32) + tier(1) + amount(8) + expiry_ts(8)] = 81 bytes
    let mut expected_message = [0u8; 81];
    expected_message[..32].copy_from_slice(program_id.as_ref());
    expected_message[32..64].copy_from_slice(claimer.as_ref());
    expected_message[64] = tier;
    expected_message[65..73].copy_from_slice(&amount.to_le_bytes());
    expected_message[73..81].copy_from_slice(&expiry_ts.to_le_bytes());

    // Read instructions sysvar data
    let ix_data = instructions_sysvar.try_borrow_data()?;

    if ix_data.len() < 2 {
        solana_program::msg!("Instructions sysvar too small");
        return Err(ProgramError::Custom(AIRDROP_ERR_MISSING_ED25519_IX));
    }

    let num_ix = u16::from_le_bytes([ix_data[0], ix_data[1]]) as usize;
    drop(ix_data);

    let mut found_valid = false;

    for ix_idx in 0..num_ix {
        let ix = match solana_program::sysvar::instructions::load_instruction_at_checked(
            ix_idx,
            instructions_sysvar,
        ) {
            Ok(ix) => ix,
            Err(_) => continue,
        };

        // Skip non-Ed25519 instructions
        if ix.program_id != ED25519_PROGRAM_ID {
            continue;
        }

        // Parse the Ed25519 instruction data
        if ix.data.len() < 2 {
            continue;
        }

        let num_signatures = ix.data[0];
        if num_signatures == 0 {
            continue;
        }

        // Each signature entry header is 14 bytes + 1 byte padding = 16 bytes
        // Starting at offset 2 (after num_signatures + padding)
        let header_size: usize = 16;
        let header_offset: usize = 2;

        if ix.data.len() < header_offset + header_size {
            continue;
        }

        let sig_offset =
            u16::from_le_bytes([ix.data[header_offset], ix.data[header_offset + 1]]) as usize;
        let sig_ix_idx =
            u16::from_le_bytes([ix.data[header_offset + 2], ix.data[header_offset + 3]]);
        let pubkey_offset =
            u16::from_le_bytes([ix.data[header_offset + 4], ix.data[header_offset + 5]]) as usize;
        let pubkey_ix_idx =
            u16::from_le_bytes([ix.data[header_offset + 6], ix.data[header_offset + 7]]);
        let msg_offset =
            u16::from_le_bytes([ix.data[header_offset + 8], ix.data[header_offset + 9]]) as usize;
        let msg_size =
            u16::from_le_bytes([ix.data[header_offset + 10], ix.data[header_offset + 11]]) as usize;
        let msg_ix_idx =
            u16::from_le_bytes([ix.data[header_offset + 12], ix.data[header_offset + 13]]);

        // All instruction indices must be 0xFFFF (same instruction)
        if sig_ix_idx != 0xFFFF || pubkey_ix_idx != 0xFFFF || msg_ix_idx != 0xFFFF {
            solana_program::msg!("Ed25519 instruction_index must be 0xFFFF (same instruction)");
            continue;
        }

        // Validate data bounds
        if sig_offset + 64 > ix.data.len()
            || pubkey_offset + 32 > ix.data.len()
            || msg_offset + msg_size > ix.data.len()
        {
            continue;
        }

        // Verify public key matches authority
        let ix_pubkey = &ix.data[pubkey_offset..pubkey_offset + 32];
        if ix_pubkey != authority.as_ref() {
            solana_program::msg!("Ed25519 signer does not match authority");
            continue;
        }

        // Verify signature matches
        let ix_signature = &ix.data[sig_offset..sig_offset + 64];
        if ix_signature != signature.as_ref() {
            solana_program::msg!("Ed25519 signature mismatch");
            continue;
        }

        // Verify message matches expected
        if msg_size != expected_message.len() {
            solana_program::msg!(
                "Message size mismatch: {} vs {}",
                msg_size,
                expected_message.len()
            );
            continue;
        }

        let ix_message = &ix.data[msg_offset..msg_offset + msg_size];
        if ix_message != expected_message {
            solana_program::msg!("Message content mismatch");
            continue;
        }

        found_valid = true;
        break;
    }

    if !found_valid {
        solana_program::msg!("No valid Ed25519 verification found for this claim");
        return Err(ProgramError::Custom(AIRDROP_ERR_INVALID_SIGNATURE));
    }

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
