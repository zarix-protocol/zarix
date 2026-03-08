//! # ZARIX Protocol
//!
//! A community-first staking and governance protocol on Solana.
//!
//! ## Modules
//!
//! - `constants` - Protocol configuration constants
//! - `state` - On-chain account structures
//! - `instruction` - Instruction definitions
//! - `processor` - Main instruction router
//! - `utils` - Helper functions
//! - `staking` - Token staking handlers
//! - `lp_gauge` - LP gauge handlers
//! - `governance` - Governance handlers
//! - `treasury` - Treasury management (20M unminted tokens)
//! - `airdrop` - Community airdrop distribution (30M tokens)
//!
//! ## Error Codes
//!
//! | Code | Description |
//! |------|-------------|
//! | 1    | Supply cap reached |
//! | 100  | Program paused |
//! | 102  | Pending proposal exists |
//! | 106  | No active proposal |
//! | 110  | Quorum/approval not met |
//! | 111  | Timelock not passed |
//! | 112  | Cancel unauthorized |
//! | 120  | Lock period incomplete |
//! | 122  | Unclaimed rewards exist |
//! | 123  | Max stake exceeded |
//! | 125  | Zero reward |
//! | 126  | Governance reserve - stakes paused |
//! | 127  | Governance reserve - claims paused |
//! | 130  | Invalid time |
//! | 131  | Accrual cap exceeded (10-year max) |
//! | 141  | Insufficient voting power |
//! | 142  | Invalid lock duration |
//! | 143  | Snapshot protection |
//! | 144  | Already voted |
//! | 145  | Recipient mismatch |
//! | 146  | Min voter count not met |
//! | 147  | Below min voting power to propose |
//! | 150  | Partial unstake: requires 3+ year lock |
//! | 151  | Partial unstake: requires 12 months wait |
//! | 152  | Monthly unstake limit |
//! | 153  | Cannot extend after voting |
//! | 156  | Insufficient network stake for governance execution |
//! | 160  | Stake pending activation |
//! | 200  | Treasury: Unauthorized |
//! | 201  | Treasury: Unauthorized developer |
//! | 202  | Treasury: Ecosystem development fund paused |
//! | 203  | Treasury: Exceeds monthly cap |
//! | 204  | Treasury: Exceeds remaining budget |
//! | 205  | Treasury: Claim too soon |
//! | 206  | Treasury: No governance approval |
//! | 207  | Treasury: Parameter mismatch |
//! | 208  | Treasury: Wrong proposal type |
//! | 209  | Treasury: Exceeds partnership budget |
//! | 210  | Treasury: Unauthorized recipient |
//! | 211  | Treasury: Already unlocked |
//! | 212  | Treasury: Lock not expired |
//! | 213  | Treasury: Nothing to claim |
//! | 214  | Treasury: Already applied (replay) |
//! | 250  | LP Gauge: Not authorized |
//! | 251  | LP Gauge: Deactivated |
//! | 300  | Airdrop: Not initialized |
//! | 301  | Airdrop: Not active |
//! | 302  | Airdrop: Claim window ended |
//! | 303  | Airdrop: Already claimed |
//! | 304  | Airdrop: Invalid proof |
//! | 305  | Airdrop: Invalid tier |
//! | 306  | Airdrop: Allocation exhausted |
//! | 307  | Airdrop: Invalid claim window |
//! | 308  | Airdrop: Unauthorized admin |
//! | 309  | Airdrop: Already finalized |

use solana_program::entrypoint;

pub mod airdrop;
pub mod constants;
pub mod governance;
pub mod instruction;
pub mod lp_gauge;
pub mod processor;
pub mod staking;
pub mod state;
pub mod treasury;
pub mod utils;

pub use constants::*;
pub use instruction::*;
pub use processor::process_instruction;
pub use state::*;
pub use utils::*;

solana_program::declare_id!("6uwVSD2u9FyZDPnyNPE8JeWyiwR2sy3ZexnVdfopXLVs");

entrypoint!(process_instruction);
