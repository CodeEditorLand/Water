//! # Flow::Test::Corroboration::Generator::Corroboration_Is_Deterministic: Corroboration_Is_Deterministic
//!
//! ## Contract
//!
//! - Leaf `Generator::Corroboration_Is_Deterministic` of
//!   `Flow::Test::Corroboration`; the parent router contract applies.

/// Proves the ledger bytes are deterministic across runs and directories.
#[test]
fn Fn() {

	let (_Temp_A, Dir_A) = crate::Support::Fixture::Fn();

	let (_Temp_B, Dir_B) = crate::Support::Fixture::Fn();

	let First = Corroboration::Fn::Fn(&Dir_A).expect("first");

	assert_eq!(First, Corroboration::Fn::Fn(&Dir_A).expect("second"));

	assert_eq!(First, Corroboration::Fn::Fn(&Dir_B).expect("other"));

	assert_eq!(
		std::fs::read(Dir_A.join("Corroboration.json")).expect("bytes"),

		std::fs::read(Dir_B.join("Corroboration.json")).expect("bytes")
	);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Corroboration, RouteState};
