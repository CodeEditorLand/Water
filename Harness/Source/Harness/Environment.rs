//! # WaterHarness::Harness::Environment: the ephemeral production environment
//!
//! ## What this is
//!
//! Resolves the harness environment directory under `WaterDir` and delegates
//! provisioning to `WaterEnvironment::Environment::Fn(..., "production")`.
//!
//! ## What it refuses
//!
//! - A failing provisioner (missing `package.json`, failing `pnpm install`):
//!   `Environment_Failed: <label>`.

use std::path::{Path, PathBuf};

/// `<WaterDir>/Harness/Environment/production`.
pub fn Directory(WaterDir:&Path) -> PathBuf {
	WaterDir.join("Harness").join("Environment").join("production")
}

/// Provisions the `production` environment, returns the installed count.
pub fn Provision(Editor:&Path, WaterDir:&Path) -> Result<usize, String> {
	let Out = Directory(WaterDir);

	WaterEnvironment::Environment::Fn(Editor, &Out, "production")
		.map_err(|Error| format!("Environment_Failed: {}", Error))
}
