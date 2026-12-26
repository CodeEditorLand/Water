//! # Flow::Test::RouteState::State::RouteState_Is_Deterministic: RouteState_Is_Deterministic
//!
//! ## Contract
//!
//! - Leaf `State::RouteState_Is_Deterministic` of `Flow::Test::RouteState`; the
//!   parent router contract applies.

/// Proves the ledger bytes are deterministic across repeated runs and distinct
/// directories.
#[test]
fn Fn() {

	let (_Temp_A, Dir_A) = crate::Support::Fixture::Fixture::Fn();

	let (_Temp_B, Dir_B) = crate::Support::Fixture::Fixture::Fn();

	let First = RouteState::Fn::Fn(&Dir_A).expect("first run");

	assert_eq!(First, RouteState::Fn::Fn(&Dir_A).expect("second run"));

	assert_eq!(
		First,

		RouteState::Fn::Fn(&Dir_B).expect("distinct directory run")
	);

	assert_eq!(
		std::fs::read(Dir_A.join("RouteState.json")).expect("bytes"),

		std::fs::read(Dir_B.join("RouteState.json")).expect("bytes")
	);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
