//! # Addon::Probe::Native::Flow: flow id from the environment
//!
//! ## Contract
//!
//! - `Fn() -> String`: flow id from `WATER_FLOW`, defaulting to `flow`.
//!
//! ## Limits
//!
//! - Reads the environment on every call.

/// Flow id from `WATER_FLOW`, defaulting to `flow`.
pub(super) fn Fn() -> String {

	std::env::var("WATER_FLOW").unwrap_or_else(|_| "flow".to_string())
}
