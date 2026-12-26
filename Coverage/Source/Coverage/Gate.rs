//! # Coverage::Coverage::Gate: hard route gate
//!
//! ## Contract
//!
//! - `Check::Fn(WaterDir:&Path) -> Result<String, String>`: hard route gate
//!   over `<WaterDir>/Coverage.json`; succeeds only when `route/gap`,
//!   `route/policyMissing` and `unmatched` are present arrays and empty,
//!   otherwise returns a detail naming the gap, policy-missing and unmatched
//!   counts and samples. A missing or non-array field is refused as
//!   `Coverage_Invalid: <path>: <pointer> is missing or not an array`.
//!
//! ## Limits
//!
//! - Reads the written ledger only; it does not recompute coverage.

pub mod Check;
