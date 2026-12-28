//! # Events::Ledger::Durable::Path: default durable store path
//!
//! ## Contract
//!
//! - `Fn(WaterDir) -> PathBuf`: returns `Env` when set, otherwise
//!   `<WaterDir>/Harness/Events.redb`.
//!
//! ## Limits
//!
//! - Delegates environment resolution to `Env::Fn`.

/// Resolves the durable store path: `WATER_EVENTS_STORE` when set, otherwise
/// `<WaterDir>/Harness/Events.redb`.
pub fn Fn(WaterDir:&FSPath) -> PathBuf {

	super::Env::Fn()
		.unwrap_or_else(|| WaterDir.join("Harness").join("Events.redb"))
}

use std::path::{Path as FSPath, PathBuf};
