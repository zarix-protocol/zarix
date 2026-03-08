//! Execute Proposal Handler

use borsh::BorshSerialize;
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    instruction::Instruction,
    program::invoke_signed,
    program_error::ProgramError,
    pubkey::Pubkey,
};

use crate::constants::*;
use crate::instruction::{ChangeType, ProposalCategory};
use crate::log_msg;
use crate::state::*;
use crate::utils::*;

/// BPF Loader Upgrade instruction discriminator
const BPF_LOADER_UPGRADE_INSTRUCTION: u32 = 3;

#[inline(never)]
pub fn execute_proposal(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    category: ProposalCategory,
) -> ProgramResult {
    log_msg!("Instruction: ExecuteProposal in {:?} category", category);

    let accounts_iter = &mut accounts.iter();
    let executor = next_account_info(accounts_iter)?;
    let program_state_info = next_account_info(accounts_iter)?;
    let clock_info = next_account_info(accounts_iter)?;

    require_signer(executor)?;
    require_clock_sysvar(clock_info)?;
    require_program_owner(program_state_info, program_id, "Program state")?;

    let mut state = load_program_state_checked(program_state_info, program_id)?;

    let (has_proposal, proposal_ref) = match category {
        ProposalCategory::Standard => (state.has_standard_proposal, &state.standard_proposal),
        ProposalCategory::Critical => (state.has_critical_proposal, &state.critical_proposal),
        ProposalCategory::Upgrade => (state.has_upgrade_proposal, &state.upgrade_proposal),
    };

    if !has_proposal || !proposal_ref.is_active {
        solana_program::msg!("No active proposal in {:?} category", category);
        return Err(ProgramError::Custom(106));
    }

    let clock_data = clock_info.data.borrow();
    let clock = deserialize_clock(&clock_data)?;
    drop(clock_data);

    if clock.unix_timestamp - proposal_ref.proposed_at > PROPOSAL_EXPIRY_SECONDS {
        solana_program::msg!(
            "Proposal expired after {} days, cleaning up",
            PROPOSAL_EXPIRY_DAYS
        );
        match category {
            ProposalCategory::Standard => {
                state.has_standard_proposal = false;
                state.standard_proposal = Proposal::default();
            }
            ProposalCategory::Critical => {
                state.has_critical_proposal = false;
                state.critical_proposal = Proposal::default();
            }
            ProposalCategory::Upgrade => {
                state.has_upgrade_proposal = false;
                state.upgrade_proposal = Proposal::default();
                state.pending_upgrade_buffer = Pubkey::default();
                state.pending_upgrade_code_hash = [0u8; 32];
            }
        }
        state.serialize(&mut &mut program_state_info.data.borrow_mut()[..])?;
        log_msg!("Expired {:?} proposal cleaned up", category);
        return Ok(());
    }

    if state.total_network_staked < MIN_NETWORK_STAKED_FOR_GOVERNANCE {
        solana_program::msg!(
            "Insufficient network stake for governance: {} / {} required",
            state.total_network_staked,
            MIN_NETWORK_STAKED_FOR_GOVERNANCE
        );
        return Err(ProgramError::Custom(156));
    }

    log_msg!("Proposal type: {:?}", proposal_ref.change_type);

    let proposal_clone = proposal_ref.clone();

    // Use snapshot from proposal creation for quorum check
    let quorum_base = if proposal_clone.snapshot_total_staked > 0 {
        proposal_clone.snapshot_total_staked
    } else {
        state.total_network_staked // fallback for legacy proposals
    };
    if !has_quorum(&proposal_clone, quorum_base, state.quorum_percent) {
        let quorum_needed = calculate_quorum_threshold(quorum_base, state.quorum_percent);
        solana_program::msg!(
            "Quorum not reached: {} / {} required ({}% of {} staked)",
            proposal_clone.total_voted,
            quorum_needed,
            state.quorum_percent,
            quorum_base
        );
        return Err(ProgramError::Custom(110));
    }

    // Check approval thresholds based on category
    match category {
        ProposalCategory::Standard => {
            if !is_approved(&proposal_clone) {
                solana_program::msg!("Approval threshold (60%) not reached");
                return Err(ProgramError::Custom(110));
            }
            if proposal_clone.unique_voter_count < state.min_voters_standard {
                solana_program::msg!(
                    "Minimum voters not reached: {} / {} required",
                    proposal_clone.unique_voter_count,
                    state.min_voters_standard
                );
                return Err(ProgramError::Custom(146));
            }
        }
        ProposalCategory::Critical => {
            if !has_supermajority(&proposal_clone) {
                solana_program::msg!("Supermajority (80%) not reached for critical change");
                return Err(ProgramError::Custom(110));
            }
            if proposal_clone.unique_voter_count < state.min_voters_supermajority {
                solana_program::msg!(
                    "Minimum voters not reached: {} / {} required",
                    proposal_clone.unique_voter_count,
                    state.min_voters_supermajority
                );
                return Err(ProgramError::Custom(146));
            }
        }
        ProposalCategory::Upgrade => {
            // Upgrade requires 85% supermajority
            if !has_upgrade_supermajority(&proposal_clone) {
                solana_program::msg!("Upgrade supermajority (85%) not reached");
                return Err(ProgramError::Custom(110));
            }
            if proposal_clone.unique_voter_count < state.min_voters_upgrade {
                solana_program::msg!(
                    "Minimum voters for upgrade not reached: {} / {} required",
                    proposal_clone.unique_voter_count,
                    state.min_voters_upgrade
                );
                return Err(ProgramError::Custom(146));
            }
        }
    }

    if proposal_clone.execution_timestamp == 0 {
        solana_program::msg!("Timelock not started yet, proposal not fully approved");
        return Err(ProgramError::Custom(111));
    }

    if clock.unix_timestamp < proposal_clone.execution_timestamp {
        let remaining = proposal_clone.execution_timestamp - clock.unix_timestamp;
        solana_program::msg!("Timelock not passed. {} seconds remaining", remaining);
        return Err(ProgramError::Custom(111));
    }

    let change_type = proposal_clone.change_type.clone();

    if category == ProposalCategory::Upgrade {
        match &change_type {
            ChangeType::UpgradeProgram { buffer, code_hash } => {
                if *buffer != state.pending_upgrade_buffer {
                    solana_program::msg!("Buffer mismatch: proposal buffer != pending buffer");
                    return Err(ProgramError::InvalidArgument);
                }
                if *code_hash != state.pending_upgrade_code_hash {
                    solana_program::msg!("Code hash mismatch");
                    return Err(ProgramError::InvalidArgument);
                }

                let program_to_upgrade = next_account_info(accounts_iter)?;
                let buffer_account = next_account_info(accounts_iter)?;
                let spill_account = next_account_info(accounts_iter)?;
                let program_data_account = next_account_info(accounts_iter)?;
                let bpf_loader = next_account_info(accounts_iter)?;
                let rent_info = next_account_info(accounts_iter)?;

                if *spill_account.key != state.deployer {
                    solana_program::msg!(
                        "Spill account must be deployer: expected {}, got {}",
                        state.deployer,
                        spill_account.key
                    );
                    return Err(ProgramError::InvalidArgument);
                }

                if buffer_account.key != buffer {
                    solana_program::msg!("Buffer account mismatch");
                    return Err(ProgramError::InvalidArgument);
                }

                // Verify buffer code_hash matches approved hash
                // Buffer layout: [0..4] discriminant, [4..5] Option tag, [5..37] authority, [37..] bytes
                {
                    let buffer_data = buffer_account.try_borrow_data()?;
                    const BUFFER_METADATA_SIZE: usize = 37;
                    if buffer_data.len() <= BUFFER_METADATA_SIZE {
                        solana_program::msg!("Buffer account too small");
                        return Err(ProgramError::InvalidAccountData);
                    }
                    let program_bytes = &buffer_data[BUFFER_METADATA_SIZE..];
                    let actual_hash = solana_program::hash::hash(program_bytes);
                    if actual_hash.to_bytes() != *code_hash {
                        solana_program::msg!(
                            "SECURITY: Buffer contents modified after governance approval!"
                        );
                        solana_program::msg!(
                            "Expected: {:?}, Actual: {:?}",
                            &code_hash[..8],
                            &actual_hash.to_bytes()[..8]
                        );
                        return Err(ProgramError::Custom(160));
                    }
                    log_msg!("Buffer integrity verified: hash matches approved code_hash");
                }

                if bpf_loader.key != &BPF_UPGRADABLE_LOADER_ID {
                    solana_program::msg!("Invalid BPF Loader program");
                    return Err(ProgramError::IncorrectProgramId);
                }

                if program_to_upgrade.key != program_id {
                    solana_program::msg!("Can only upgrade self");
                    return Err(ProgramError::InvalidArgument);
                }

                let (program_state_pda, bump) =
                    Pubkey::find_program_address(&[b"state"], program_id);

                if program_state_info.key != &program_state_pda {
                    solana_program::msg!("Program state PDA mismatch");
                    return Err(ProgramError::InvalidAccountData);
                }

                let upgrade_ix = Instruction {
                    program_id: BPF_UPGRADABLE_LOADER_ID,
                    accounts: vec![
                        solana_program::instruction::AccountMeta::new(
                            *program_data_account.key,
                            false,
                        ),
                        solana_program::instruction::AccountMeta::new(
                            *program_to_upgrade.key,
                            false,
                        ),
                        solana_program::instruction::AccountMeta::new(*buffer_account.key, false),
                        solana_program::instruction::AccountMeta::new(*spill_account.key, true),
                        solana_program::instruction::AccountMeta::new_readonly(
                            solana_program::sysvar::rent::id(),
                            false,
                        ),
                        solana_program::instruction::AccountMeta::new_readonly(
                            solana_program::sysvar::clock::id(),
                            false,
                        ),
                        solana_program::instruction::AccountMeta::new_readonly(
                            program_state_pda,
                            true,
                        ),
                    ],
                    data: BPF_LOADER_UPGRADE_INSTRUCTION.to_le_bytes().to_vec(),
                };

                let signer_seeds: &[&[u8]] = &[b"state", &[bump]];

                invoke_signed(
                    &upgrade_ix,
                    &[
                        program_data_account.clone(),
                        program_to_upgrade.clone(),
                        buffer_account.clone(),
                        spill_account.clone(),
                        rent_info.clone(),
                        clock_info.clone(),
                        program_state_info.clone(),
                        bpf_loader.clone(),
                    ],
                    &[signer_seeds],
                )?;

                log_msg!("Program upgrade executed successfully via BPF Loader");
            }
            _ => {
                solana_program::msg!("Invalid change type for Upgrade category execution");
                return Err(ProgramError::InvalidArgument);
            }
        }
    } else {
        execute_change(&mut state, &change_type)?;
    }

    // Non-treasury types: update nonce now. Treasury types update in apply_treasury_changes.
    let needs_treasury_apply = matches!(
        change_type,
        ChangeType::AdjustEcosystemDevCap { .. }
            | ChangeType::PauseEcosystemDev { .. }
            | ChangeType::UpdateDeveloperAddress { .. }
            | ChangeType::ApprovePartnership { .. }
    );

    match category {
        ProposalCategory::Standard => {
            state.standard_proposal.is_executed = true;
            state.standard_proposal.is_active = false;
            state.has_standard_proposal = false;
            if !needs_treasury_apply {
                state.last_applied_standard_nonce = state.standard_proposal.proposed_at;
            }
        }
        ProposalCategory::Critical => {
            state.critical_proposal.is_executed = true;
            state.critical_proposal.is_active = false;
            state.has_critical_proposal = false;
            if !needs_treasury_apply {
                state.last_applied_critical_nonce = state.critical_proposal.proposed_at;
            }
        }
        ProposalCategory::Upgrade => {
            state.upgrade_proposal.is_executed = true;
            state.upgrade_proposal.is_active = false;
            state.has_upgrade_proposal = false;
            state.pending_upgrade_buffer = Pubkey::default();
            state.pending_upgrade_code_hash = [0u8; 32];
        }
    }

    state.serialize(&mut &mut program_state_info.data.borrow_mut()[..])?;

    log_msg!("{:?} proposal executed successfully", category);

    Ok(())
}

fn execute_change(state: &mut ProgramState, change_type: &ChangeType) -> ProgramResult {
    match change_type {
        ChangeType::UpdateMinStakeAmount { new_min_amount } => {
            state.min_stake_amount = *new_min_amount;
            log_msg!("Min stake amount updated to: {}", new_min_amount);
        }
        ChangeType::UpdateClaimPeriod { new_period_seconds } => {
            state.claim_period_seconds = *new_period_seconds;
            log_msg!("Claim period updated to: {} seconds", new_period_seconds);
        }
        ChangeType::SetPause { paused } => {
            state.is_paused = *paused;
            log_msg!("Program paused: {}", paused);
        }
        ChangeType::UpdateTimelock { new_seconds } => {
            state.timelock_seconds = *new_seconds;
            log_msg!("Timelock updated to: {} seconds", new_seconds);
        }
        ChangeType::UpdateQuorum { new_quorum_percent } => {
            use crate::constants::{MAX_QUORUM_PERCENT, MIN_QUORUM_PERCENT};
            if (*new_quorum_percent as u64) < MIN_QUORUM_PERCENT
                || (*new_quorum_percent as u64) > MAX_QUORUM_PERCENT
            {
                solana_program::msg!(
                    "Quorum must be between {}% and {}%",
                    MIN_QUORUM_PERCENT,
                    MAX_QUORUM_PERCENT
                );
                return Err(ProgramError::InvalidArgument);
            }
            state.quorum_percent = *new_quorum_percent;
            log_msg!("Quorum updated to: {}%", new_quorum_percent);
        }
        ChangeType::AddLPGauge { pool_mint } => {
            for i in 0..state.authorized_gauge_count as usize {
                if state.authorized_gauges[i] == *pool_mint {
                    solana_program::msg!("LP Gauge already authorized");
                    return Err(ProgramError::InvalidArgument);
                }
            }

            if state.authorized_gauge_count >= 10 {
                solana_program::msg!("Maximum 10 LP gauges allowed");
                return Err(ProgramError::InvalidArgument);
            }

            state.authorized_gauges[state.authorized_gauge_count as usize] = *pool_mint;
            state.authorized_gauge_count += 1;

            log_msg!(
                "LP Gauge authorized: {} (total: {})",
                pool_mint,
                state.authorized_gauge_count
            );
        }
        ChangeType::DeactivateLPGauge { gauge } => {
            let mut found = false;
            for i in 0..state.authorized_gauge_count as usize {
                if state.authorized_gauges[i] == *gauge {
                    for j in i..(state.authorized_gauge_count as usize - 1) {
                        state.authorized_gauges[j] = state.authorized_gauges[j + 1];
                    }
                    state.authorized_gauges[state.authorized_gauge_count as usize - 1] =
                        Pubkey::default();
                    state.authorized_gauge_count -= 1;
                    found = true;
                    break;
                }
            }

            if !found {
                solana_program::msg!("LP Gauge not found in authorized list");
                return Err(ProgramError::InvalidArgument);
            }

            log_msg!(
                "LP Gauge deactivated: {} (remaining: {})",
                gauge,
                state.authorized_gauge_count
            );
        }
        ChangeType::UpdateAllocationRatio { staker_percentage } => {
            if *staker_percentage < MIN_STAKER_PERCENTAGE
                || *staker_percentage > MAX_STAKER_PERCENTAGE
            {
                solana_program::msg!(
                    "Invalid staker percentage: must be between {}% and {}%",
                    MIN_STAKER_PERCENTAGE,
                    MAX_STAKER_PERCENTAGE
                );
                return Err(ProgramError::InvalidArgument);
            }

            let _old_percentage = state.staker_reward_percentage;
            state.staker_reward_percentage = *staker_percentage;

            let _lp_percentage = 100 - staker_percentage;

            log_msg!(
                "Allocation ratio updated: {}% Stakers / {}% LPs",
                staker_percentage,
                _lp_percentage
            );
        }
        ChangeType::UpdateVotingMultipliers {
            multiplier_1_year,
            multiplier_2_year,
            multiplier_3_year,
            multiplier_4_year,
            multiplier_5_year,
            multiplier_6_year,
            multiplier_7_year,
        } => {
            state.voting_multiplier_1_year = *multiplier_1_year;
            state.voting_multiplier_2_year = *multiplier_2_year;
            state.voting_multiplier_3_year = *multiplier_3_year;
            state.voting_multiplier_4_year = *multiplier_4_year;
            state.voting_multiplier_5_year = *multiplier_5_year;
            state.voting_multiplier_6_year = *multiplier_6_year;
            state.voting_multiplier_7_year = *multiplier_7_year;
            log_msg!("Voting multipliers updated");
        }
        ChangeType::UpdateLPMultipliers {
            multiplier_no_lock,
            multiplier_7_days,
            multiplier_30_days,
            multiplier_90_days,
            multiplier_180_days,
            multiplier_365_days,
        } => {
            state.lp_multiplier_no_lock = *multiplier_no_lock;
            state.lp_multiplier_7_days = *multiplier_7_days;
            state.lp_multiplier_30_days = *multiplier_30_days;
            state.lp_multiplier_90_days = *multiplier_90_days;
            state.lp_multiplier_180_days = *multiplier_180_days;
            state.lp_multiplier_365_days = *multiplier_365_days;
            log_msg!("LP multipliers updated");
        }
        ChangeType::UpdateMinVotingPowerToPropose {
            new_min_voting_power,
        } => {
            let _old_value = state.min_voting_power_to_propose;
            state.min_voting_power_to_propose = *new_min_voting_power;
            log_msg!(
                "Min voting power to propose updated: {} -> {} VP",
                _old_value,
                new_min_voting_power
            );
        }
        ChangeType::AdjustEcosystemDevCap { new_cap } => {
            if *new_cap > crate::constants::TREASURY_MAX_MONTHLY_CAP {
                solana_program::msg!(
                    "New cap {} exceeds maximum {}",
                    new_cap,
                    crate::constants::TREASURY_MAX_MONTHLY_CAP
                );
                return Err(ProgramError::InvalidArgument);
            }
            log_msg!(
                "Ecosystem Development Fund cap adjustment approved: {} ZARIX/month",
                new_cap
            );
        }
        ChangeType::PauseEcosystemDev { paused } => {
            log_msg!(
                "Ecosystem Development Fund pause {} approved",
                if *paused { "ON" } else { "OFF" }
            );
        }
        ChangeType::UpdateDeveloperAddress { new_address } => {
            log_msg!("Developer address change approved: {}", new_address);
        }
        ChangeType::ApprovePartnership {
            amount,
            recipient,
            lock_duration_days,
            purpose_hash: _,
        } => {
            log_msg!(
                "Partnership approved: {} ZARIX to {} (lock: {} days)",
                amount,
                recipient,
                lock_duration_days
            );
        }
        ChangeType::UpgradeProgram { buffer, code_hash } => {
            log_msg!(
                "Program upgrade approved: buffer={}, code_hash={:?}",
                buffer,
                &code_hash[..8]
            );
        }
        ChangeType::UpdateMinVoters {
            new_min_voters_standard,
            new_min_voters_supermajority,
            new_min_voters_upgrade,
        } => {
            let old_standard = state.min_voters_standard;
            let old_supermajority = state.min_voters_supermajority;
            let old_upgrade = state.min_voters_upgrade;

            state.min_voters_standard = *new_min_voters_standard;
            state.min_voters_supermajority = *new_min_voters_supermajority;
            state.min_voters_upgrade = *new_min_voters_upgrade;

            log_msg!(
                "Min voters updated: Standard {} -> {}, Supermajority {} -> {}, Upgrade {} -> {}",
                old_standard,
                new_min_voters_standard,
                old_supermajority,
                new_min_voters_supermajority,
                old_upgrade,
                new_min_voters_upgrade
            );
        }
    }
    Ok(())
}
