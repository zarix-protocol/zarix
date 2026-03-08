//! Initialize Staking Program

use borsh::BorshDeserialize;
use borsh::BorshSerialize;
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program::invoke,
    program::invoke_signed,
    program_error::ProgramError,
    program_pack::Pack,
    pubkey::Pubkey,
    sysvar::{rent::Rent, SysvarSerialize},
};

use crate::constants::*;
use crate::log_msg;
use crate::state::*;
use crate::utils::*;

/// Initialize the ZARIX Protocol
#[inline(never)]
pub fn initialize(program_id: &Pubkey, accounts: &[AccountInfo]) -> ProgramResult {
    log_msg!("Instruction: Initialize ZARIX Protocol");

    let accounts_iter = &mut accounts.iter();
    let deployer = next_account_info(accounts_iter)?;
    let program_state_info = next_account_info(accounts_iter)?;
    let token_mint_info = next_account_info(accounts_iter)?;
    let deployer_token_account = next_account_info(accounts_iter)?;
    let vault_account_info = next_account_info(accounts_iter)?;
    let system_program = next_account_info(accounts_iter)?;
    let rent_info = next_account_info(accounts_iter)?;
    let token_program = next_account_info(accounts_iter)?;
    let clock_info = next_account_info(accounts_iter)?;

    require_signer(deployer)?;
    require_system_program(system_program)?;
    require_token_program(token_program)?;
    require_clock_sysvar(clock_info)?;

    let (state_pda, state_bump) = Pubkey::find_program_address(&[b"state"], program_id);
    if state_pda != *program_state_info.key {
        solana_program::msg!("Invalid program state PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    if program_state_info.data_len() > 0 && program_state_info.lamports() > 0 {
        let existing_data = program_state_info.try_borrow_data()?;
        if existing_data.len() >= std::mem::size_of::<ProgramState>() {
            if let Ok(existing_state) = ProgramState::try_from_slice(&existing_data) {
                if existing_state.is_initialized {
                    solana_program::msg!("Program already initialized");
                    return Err(ProgramError::AccountAlreadyInitialized);
                }
            }
        }
    }

    if token_mint_info.owner != &spl_token::id() {
        solana_program::msg!("Invalid token mint owner");
        return Err(ProgramError::InvalidAccountData);
    }

    let rent = Rent::from_account_info(rent_info)?;
    let space = std::mem::size_of::<ProgramState>();
    let lamports = rent.minimum_balance(space);

    create_pda_account_safe(
        deployer,
        program_state_info,
        system_program,
        space as u64,
        lamports,
        program_id,
        &[b"state", &[state_bump]],
    )?;

    let (vault_pda, vault_bump) = Pubkey::find_program_address(&[b"vault"], program_id);
    if vault_pda != *vault_account_info.key {
        solana_program::msg!("Invalid vault PDA");
        return Err(ProgramError::InvalidAccountData);
    }

    // Transfer mint authority to vault PDA
    invoke(
        &spl_token::instruction::set_authority(
            token_program.key,
            token_mint_info.key,
            Some(&vault_pda),
            spl_token::instruction::AuthorityType::MintTokens,
            deployer.key,
            &[],
        )?,
        &[
            token_mint_info.clone(),
            deployer.clone(),
            token_program.clone(),
        ],
    )?;
    log_msg!("Mint authority transferred to vault PDA: {}", vault_pda);

    // Renounce freeze authority permanently
    invoke(
        &spl_token::instruction::set_authority(
            token_program.key,
            token_mint_info.key,
            None,
            spl_token::instruction::AuthorityType::FreezeAccount,
            deployer.key,
            &[],
        )?,
        &[
            token_mint_info.clone(),
            deployer.clone(),
            token_program.clone(),
        ],
    )?;
    log_msg!("Freeze authority permanently renounced");

    let deployer_token_data = deployer_token_account.try_borrow_data()?;
    if deployer_token_data.len() < spl_token::state::Account::LEN {
        solana_program::msg!("Invalid deployer token account");
        return Err(ProgramError::InvalidAccountData);
    }
    let deployer_token_acc = spl_token::state::Account::unpack(&deployer_token_data)?;
    drop(deployer_token_data);

    if deployer_token_acc.owner != *deployer.key {
        solana_program::msg!("Deployer token account does not belong to deployer");
        return Err(ProgramError::InvalidAccountData);
    }

    if deployer_token_acc.mint != *token_mint_info.key {
        solana_program::msg!("Deployer token account mint mismatch");
        return Err(ProgramError::InvalidAccountData);
    }

    // Mint initial supply to deployer (currently 0, all tokens minted on-demand)
    log_msg!("Minting initial supply: {} tokens", INITIAL_SUPPLY);
    invoke_signed(
        &spl_token::instruction::mint_to(
            token_program.key,
            token_mint_info.key,
            deployer_token_account.key,
            &vault_pda,
            &[],
            INITIAL_SUPPLY,
        )?,
        &[
            token_mint_info.clone(),
            deployer_token_account.clone(),
            vault_account_info.clone(),
            token_program.clone(),
        ],
        &[&[b"vault", &[vault_bump]]],
    )?;

    let clock_data = clock_info.data.borrow();
    let clock = deserialize_clock(&clock_data)?;

    create_initial_state(
        program_state_info,
        deployer.key,
        token_mint_info.key,
        clock.unix_timestamp,
    )
}

/// Create initial program state on heap and serialize
#[inline(never)]
fn create_initial_state(
    program_state_info: &AccountInfo,
    deployer: &Pubkey,
    token_mint: &Pubkey,
    timestamp: i64,
) -> ProgramResult {
    let state = Box::new(ProgramState {
        discriminator: PROGRAM_STATE_DISCRIMINATOR,
        deployer: *deployer,
        token_mint: *token_mint,
        min_stake_amount: DEFAULT_MIN_STAKE_AMOUNT,
        total_supply: INITIAL_SUPPLY,
        total_network_staked: 0,
        staker_reward_pool_balance: NETWORK_PARTICIPATION_POOL * DEFAULT_STAKER_PERCENTAGE as u64
            / 100,
        lp_reward_pool_balance: NETWORK_PARTICIPATION_POOL
            * (100 - DEFAULT_STAKER_PERCENTAGE as u64)
            / 100,
        ecosystem_dev_fund_balance: ECOSYSTEM_DEV_FUND,
        is_initialized: true,
        is_paused: false,
        genesis_timestamp: timestamp,
        last_distribution_timestamp: timestamp,
        claim_period_seconds: DEFAULT_CLAIM_PERIOD_SECONDS,
        current_halving_phase: 0,
        staker_reward_percentage: DEFAULT_STAKER_PERCENTAGE,
        timelock_seconds: EXECUTION_TIMELOCK_SECONDS,
        quorum_percent: DEFAULT_QUORUM_PERCENT as u8,

        // Governance-adjustable min voters (can only INCREASE from floor)
        min_voters_standard: DEFAULT_MIN_VOTERS_STANDARD,
        min_voters_supermajority: DEFAULT_MIN_VOTERS_SUPERMAJORITY,
        min_voters_upgrade: DEFAULT_MIN_VOTERS_UPGRADE,

        has_standard_proposal: false,
        standard_proposal: Proposal::default(),
        has_critical_proposal: false,
        critical_proposal: Proposal::default(),
        has_upgrade_proposal: false,
        upgrade_proposal: Proposal::default(),
        min_voting_power_to_propose: DEFAULT_MIN_VOTING_POWER_TO_PROPOSE,

        pending_upgrade_buffer: Pubkey::default(),
        pending_upgrade_code_hash: [0u8; 32],

        pending_network_stake: 0,
        epoch_snapshots: [0; EPOCH_SNAPSHOT_COUNT],
        current_snapshot_index: 0,
        last_epoch_processed: 0,

        voting_multiplier_1_year: VOTING_MULTIPLIER_1_YEAR,
        voting_multiplier_2_year: VOTING_MULTIPLIER_2_YEAR,
        voting_multiplier_3_year: VOTING_MULTIPLIER_3_YEAR,
        voting_multiplier_4_year: VOTING_MULTIPLIER_4_YEAR,
        voting_multiplier_5_year: VOTING_MULTIPLIER_5_YEAR,
        voting_multiplier_6_year: VOTING_MULTIPLIER_6_YEAR,
        voting_multiplier_7_year: VOTING_MULTIPLIER_7_YEAR,
        lp_multiplier_no_lock: LP_MULTIPLIER_NO_LOCK,
        lp_multiplier_7_days: LP_MULTIPLIER_7_DAYS,
        lp_multiplier_30_days: LP_MULTIPLIER_30_DAYS,
        lp_multiplier_90_days: LP_MULTIPLIER_90_DAYS,
        lp_multiplier_180_days: LP_MULTIPLIER_180_DAYS,
        lp_multiplier_365_days: LP_MULTIPLIER_365_DAYS,

        authorized_gauge_count: 0,
        authorized_gauges: [Pubkey::default(); 10],

        last_applied_standard_nonce: 0,
        last_applied_critical_nonce: 0,
        last_applied_upgrade_nonce: 0,
        global_total_weighted_lp: 0,
        _reserved: [0u8; 240],
    });

    state.serialize(&mut &mut program_state_info.data.borrow_mut()[..])?;

    log_msg!("ZARIX Protocol initialized successfully");
    log_msg!("Genesis timestamp: {}", timestamp);

    Ok(())
}
