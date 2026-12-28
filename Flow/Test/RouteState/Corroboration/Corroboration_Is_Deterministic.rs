//! # Flow::Test::RouteState::Corroboration::Corroboration_Is_Deterministic: Corroboration_Is_Deterministic
//!
//! ## Contract
//!
//! - Leaf `Corroboration::Corroboration_Is_Deterministic` of
//!   `Flow::Test::RouteState`; the parent router contract applies.

/// Proves corroboration ledgers are deterministic across directories even when
/// `Sources` are written unsorted.
#[test]
fn Fn() {

	let (_Temp_A, Dir_A) = crate::Support::Fixture::Fixture::Fn();

	let (_Temp_B, Dir_B) = crate::Support::Fixture::Fixture::Fn();

	let Rows = json!([
		{
			"Agree": true,
			"Independent": true,
			"Sources": ["replay:Replay.json", "oracle:Test/Configuration"],
			"Surface": "VSCodeAPI/observed",
			"Witness": "oracle test and replay agree",
		},
	]);

	crate::Support::Fixture::Write::Fn(&Dir_A, "Corroboration.json", &Rows);

	crate::Support::Fixture::Write::Fn(&Dir_B, "Corroboration.json", &Rows);

	let First = RouteState::Fn::Fn(&Dir_A).expect("first");

	assert_eq!(First, RouteState::Fn::Fn(&Dir_A).expect("second"));

	assert_eq!(First, RouteState::Fn::Fn(&Dir_B).expect("other"));

	assert_eq!(
		std::fs::read(Dir_A.join("RouteState.json")).expect("bytes"),

		std::fs::read(Dir_B.join("RouteState.json")).expect("bytes")
	);

	assert_eq!(
		crate::Support::Text::Row::Fn(&First, "VSCodeAPI/observed")["Corroboration"]
			["Sources"],

		json!(["oracle:Test/Configuration", "replay:Replay.json"])
	);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
