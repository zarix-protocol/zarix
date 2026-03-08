//! ZARIX Treasury Module
//!
//! Manages unminted ZARIX tokens for ecosystem development and partnerships.
//! All tokens remain unminted until governance-approved release.

mod apply_changes;
mod claim_ecosystem_dev;
mod claim_partnership_unlock;
mod initialize;
mod release_partnership;

pub use apply_changes::apply_treasury_changes;
pub use claim_ecosystem_dev::claim_ecosystem_dev_fund;
pub use claim_partnership_unlock::claim_partnership_unlock;
pub use initialize::initialize_treasury;
pub use release_partnership::release_partnership;
