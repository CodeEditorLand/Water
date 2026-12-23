//! # Harness::Harness::Environment: the ephemeral production environment
//!
//! ## Contract
//!
//! - `Directory(WaterDir) -> PathBuf`:
//!   `<WaterDir>/Harness/Environment/production`.
//! - `Provision(Editor, WaterDir) -> Result<usize, String>`: delegates to
//!   `Environment::Environment::Fn(Editor, <directory>, "production")` and
//!   returns the installed count. `Editor` is the upstream checkout that
//!   supplies the environment roots; the probed server itself is Rest's
//!   compiled build (`Harness::Server`).
//! - Refuses a failing provisioner (missing `package.json`, failing `pnpm
//!   install`) when `Environment::Environment::Fn` returns `Err`
//!   (`Environment_Failed: <message>`, mechanism: `Result` via `map_err`).
//!
//! ## Limits
//!
//! - Does not reuse or clean an existing environment; provisioning is entirely
//!   `Environment::Environment::Fn`'s contract.

use std::path::{Path, PathBuf};

/// `<WaterDir>/Harness/Environment/production`.
pub fn Directory(WaterDir:&Path) -> PathBuf {
	WaterDir.join("Harness").join("Environment").join("production")
}

/// Provisions the `production` environment, returns the installed count.
///
/// # Errors
///
/// Returns `Environment_Failed: <message>` when the provisioner fails.
pub fn Provision(Editor:&Path, WaterDir:&Path) -> Result<usize, String> {
	Environment::Environment::Fn(Editor, &Directory(WaterDir), "production")
		.map_err(|Error| format!("Environment_Failed: {}", Error))
}
