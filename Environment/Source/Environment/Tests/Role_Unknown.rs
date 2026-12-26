//! # Environment::Environment::Tests::Role_Unknown: unsupported role refusal
//!
//! ## Contract
//!
//! - Checks that an unsupported role returns `Role_Unknown`.
//!
//! ## Limits
//!
//! - Offline path only; no pnpm install is run.

/// Checks that an unsupported role returns `Role_Unknown`.
#[test]
fn Fn() {

	let Root = Scratch("role");

	assert_eq!(
		super::super::Fn(&Root, &Root.join("Out"), "unknown"),

		Err("Role_Unknown".into())
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use super::Scratch::Fn as Scratch;
