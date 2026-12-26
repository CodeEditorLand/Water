//! # Flow::Test::RouteState::State::RouteState_Refuses_Promoted_ProductTile_When_Corroboration_Lost: RouteState_Refuses_Promoted_ProductTile_When_Corroboration_Lost
//!
//! ## Contract
//!
//! - Leaf `State::RouteState_Refuses_Promoted_ProductTile_When_Corroboration_Lost` of `Flow::Test::RouteState`; the parent router contract applies.

/// Proves a previously promoted `ProductTile` whose corroboration is removed,
/// disagrees, loses independence or falls into the route gap is refused and the
/// existing ledger is left untouched.
#[test]
fn Fn() {

	crate::Support::Fixture::Assert_Corroboration_Lost::Fn(|Dir| {
		crate::Support::Fixture::Write::Fn(
			Dir,

			"Corroboration.json",

			&json!([]),
		);
	});

	crate::Support::Fixture::Assert_Corroboration_Lost::Fn(|Dir| {
		crate::Support::Fixture::Write::Fn(
			Dir,

			"Corroboration.json",

			&json!([
				{
					"Agree": false,
					"Independent": false,
					"Sources": ["oracle:Test/Configuration", "replay:Replay.json"],
					"Surface": "VSCodeAPI/observed",
					"Witness": "oracle disagrees with the recorded replay",
				},
			]),
		);
	});

	crate::Support::Fixture::Assert_Corroboration_Lost::Fn(|Dir| {
		crate::Support::Fixture::Write::Fn(
			Dir,

			"Corroboration.json",

			&json!([
				{
					"Agree": true,
					"Independent": false,
					"Sources": ["static:Policy.json"],
					"Surface": "VSCodeAPI/observed",
					"Witness": "policy row agrees but is not independent",
				},
			]),
		);
	});

	crate::Support::Fixture::Assert_Corroboration_Lost::Fn(|Dir| {
		let Path = Dir.join("Coverage.json");

		let mut Coverage = JSON::Read::Fn(&Path).expect("coverage");

		Coverage["route"]["gap"] = json!(["VSCodeAPI/observed"]);

		JSON::Write::Fn(&Path, &Coverage).expect("write coverage");
	});
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
