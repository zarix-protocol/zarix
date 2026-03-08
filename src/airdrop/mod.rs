//! ZARIX Airdrop Module
//!
//! ZARIX is 100% DECENTRALIZED - Airdrop initialization is permissionless.
//! Anyone can initialize the airdrop (one-time operation).
//! Open Airdrop model - eligibility checked by backend.
//! Handles the 30M community airdrop distribution.
//! Tokens are minted on-demand when users claim.

mod admin;
mod claim;
mod finalize;
mod initialize;

pub use admin::toggle_airdrop_active;
pub use claim::claim_airdrop;
pub use finalize::finalize_and_burn_unclaimed;
pub use initialize::initialize_airdrop;
