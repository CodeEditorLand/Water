//! # Emit::Gate::Schema: ledger schema version
//!
//! ## Contract
//!
//! - `Const:&str`: the ledger schema version this gate understands
//!   (`RouteState/0.0.1`).
//!
//! ## Limits
//!
//! - A literal version string.

/// Ledger schema version this gate understands.
pub(super) const Const:&str = "RouteState/0.0.1";
