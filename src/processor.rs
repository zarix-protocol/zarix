//! ZARIX Protocol Instruction Processor

use borsh::BorshDeserialize;
use solana_program::{
    account_info::AccountInfo, entrypoint::ProgramResult, program_error::ProgramError,
    pubkey::Pubkey,
};

use crate::airdrop;
use crate::governance;
use crate::instruction::StakingInstruction;
use crate::lp_gauge;
use crate::staking;
use crate::treasury;

/// Main instruction processor
pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction = StakingInstruction::try_from_slice(instruction_data)
        .map_err(|_| ProgramError::InvalidInstructionData)?;

    match instruction {
        // Staking
        StakingInstruction::Initialize => staking::initialize(program_id, accounts),
        StakingInstruction::Stake {
            amount,
            lock_duration_days,
        } => staking::stake(program_id, accounts, amount, lock_duration_days),
        StakingInstruction::ClaimReward { stake_index } => {
            staking::claim_reward(program_id, accounts, stake_index)
        }
        StakingInstruction::Unstake { stake_index } => {
            staking::unstake(program_id, accounts, stake_index)
        }
        StakingInstruction::PartialUnstake { stake_index } => {
            staking::partial_unstake(program_id, accounts, stake_index)
        }
        StakingInstruction::ExtendLock {
            stake_index,
            new_lock_duration_days,
        } => staking::extend_lock(program_id, accounts, stake_index, new_lock_duration_days),

        // LP Gauge
        StakingInstruction::InitializeLPGauge { pool_mint } => {
            lp_gauge::initialize_lp_gauge(program_id, accounts, pool_mint)
        }
        StakingInstruction::StakeLP {
            amount,
            lock_duration_days,
        } => lp_gauge::stake_lp(program_id, accounts, amount, lock_duration_days),
        StakingInstruction::ClaimLPRewards { stake_index } => {
            lp_gauge::claim_lp_rewards(program_id, accounts, stake_index)
        }
        StakingInstruction::UnstakeLP { stake_index } => {
            lp_gauge::unstake_lp(program_id, accounts, stake_index)
        }
        StakingInstruction::ExtendLPLock {
            stake_index,
            new_lock_duration_days,
        } => lp_gauge::extend_lp_lock(program_id, accounts, stake_index, new_lock_duration_days),

        // Governance
        StakingInstruction::ProposeChange { change_type } => {
            governance::propose_change(program_id, accounts, change_type)
        }
        StakingInstruction::ApproveProposal { category } => {
            governance::approve_proposal(program_id, accounts, category)
        }
        StakingInstruction::RejectProposal { category } => {
            governance::reject_proposal(program_id, accounts, category)
        }
        StakingInstruction::ExecuteProposal { category } => {
            governance::execute_proposal(program_id, accounts, category)
        }
        StakingInstruction::CancelProposal { category } => {
            governance::cancel_proposal(program_id, accounts, category)
        }

        // Token Metadata
        StakingInstruction::CreateTokenMetadata { name, symbol, uri } => {
            governance::create_token_metadata(program_id, accounts, name, symbol, uri)
        }

        // Treasury Management
        StakingInstruction::InitializeTreasury { developer_address } => {
            treasury::initialize_treasury(program_id, accounts, developer_address)
        }
        StakingInstruction::ClaimEcosystemDevFund { amount } => {
            treasury::claim_ecosystem_dev_fund(program_id, accounts, amount)
        }
        StakingInstruction::ReleasePartnership {
            amount,
            recipient,
            lock_duration_days,
            purpose_hash,
        } => treasury::release_partnership(
            program_id,
            accounts,
            amount,
            recipient,
            lock_duration_days,
            purpose_hash,
        ),
        StakingInstruction::ClaimPartnershipUnlock { partnership_index } => {
            treasury::claim_partnership_unlock(program_id, accounts, partnership_index)
        }
        StakingInstruction::ApplyTreasuryChanges { change_type } => {
            treasury::apply_treasury_changes(program_id, accounts, change_type)
        }

        // Airdrop
        StakingInstruction::InitializeAirdrop { authority } => {
            airdrop::initialize_airdrop(program_id, accounts, authority)
        }
        StakingInstruction::ClaimAirdrop {
            tier,
            amount,
            signature,
            expiry_ts,
        } => airdrop::claim_airdrop(program_id, accounts, tier, amount, signature, expiry_ts),
        StakingInstruction::ToggleAirdropActive { is_active } => {
            airdrop::toggle_airdrop_active(program_id, accounts, is_active)
        }
        StakingInstruction::FinalizeAirdrop => {
            airdrop::finalize_and_burn_unclaimed(program_id, accounts)
        }
    }
}
