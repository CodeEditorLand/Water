//! # Events::Ledger::Durable::Env: durable store path from the environment
//!
//! ## Contract
//!
//! - `Fn() -> Option<PathBuf>`: returns `WATER_EVENTS_STORE` when set and
//!   non-empty.
//!
//! ## Limits
//!
//! - Trims the variable; an unset, empty or whitespace-only value yields
//!   `None`.

/// Resolves the store path from `WATER_EVENTS_STORE`, else `None`.
pub fn Fn() -> Option<PathBuf> {

	std::env::var("WATER_EVENTS_STORE")
		.ok()
		.map(|Value| Value.trim().to_string())
		.filter(|Value| !Value.is_empty())
		.map(PathBuf::from)
}

use std::path::PathBuf;
