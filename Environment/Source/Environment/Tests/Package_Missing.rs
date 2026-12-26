//! # Environment::Environment::Tests::Package_Missing: missing package refusal
//!
//! ## Contract
//!
//! - Checks that a missing `package.json` returns `Package_Missing`.
//!
//! ## Limits
//!
//! - Offline path only; no pnpm install is run.

/// Checks that a missing `package.json` returns `Package_Missing`.
#[test]
fn Fn() {

	let Root = Scratch("package");

	assert_eq!(
		super::super::Fn(&Root, &Root.join("Out"), "development"),

		Err("Package_Missing".into())
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use super::Scratch::Fn as Scratch;
