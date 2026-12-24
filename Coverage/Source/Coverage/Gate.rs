//! # Coverage::Coverage::Gate: hard route gate
//!
//! ## Contract
//!
//! - `Check::Fn(WaterDir:&Path) -> Result<String, String>`: hard route gate
//!   over `<WaterDir>/Coverage.json`; succeeds only when `route/gap`,
//!   `route/policyMissing` and `unmatched` are empty, otherwise returns a
//!   detail naming the gap, policy-missing and unmatched counts and samples.
//!
//! ## Limits
//!
//! - Reads the written ledger only; it does not recompute coverage.

pub mod Check;
