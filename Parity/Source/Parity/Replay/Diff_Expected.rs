//! # Parity::Parity::Replay::Diff_Expected: Diff Expected
//!
//! ## Contract
//!
//! - Leaf `Diff_Expected` of `Parity::Parity::Replay`; the parent router
//!   contract applies.

/// Whether a replay diff `Class` is a provider-boundary outcome (not a model
/// match): `Passthrough` and `Relay` cannot replay an upstream result.
pub fn Fn(Class:&str) -> bool {

	matches!(Class, "Provider_Passthrough" | "Provider_Relay")
}
