//! # Reverse::Identity::Resolve: normalization and gate delegates
//!
//! Router for the normalization children; each child owns its contract.

/// Naming gate.
#[path = "Gate.rs"]
pub mod Gate;

/// Exact 1:1 port normalization.
#[path = "Normalize.rs"]
pub mod Normalize;

/// Schema-first normalization.
#[path = "Preferred.rs"]
pub mod Preferred;
