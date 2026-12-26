//! # Flow::Test::RouteState::Support::Fixture::Assert_Corroboration_Lost: Assert_Corroboration_Lost

//! ## Contract
//!
//! - Leaf `Support::Fixture::Assert_Corroboration_Lost` of
//!   `Flow::Test::RouteState`; the parent router contract applies.

/// Asserts a promoted ledger refuses a lost-corroboration rebuild without
/// rewriting `RouteState.json`.
pub fn Fn(Mutate:impl Fn(&Path)) {

	let (_Temp, Dir) = crate::Support::Fixture::Promoted::Fn();

	let Ledger_Path = Dir.join("RouteState.json");

	let Before = std::fs::read(&Ledger_Path).expect("ledger bytes before");

	Mutate(&Dir);

	let Error =
		RouteState::Fn::Fn(&Dir).expect_err("must refuse lost corroboration");

	assert!(Error.contains("ProductTile_Corroboration_Lost"), "{Error}");

	assert!(Error.contains("VSCodeAPI/observed"), "{Error}");

	assert_eq!(
		Before,

		std::fs::read(&Ledger_Path).expect("ledger bytes after"),

		"refusal must not rewrite the ledger"
	);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
