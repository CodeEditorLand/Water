//! # Flow::Test::RouteState::Support::Fixture::Promoted: Promoted

//! ## Contract
//!
//! - Leaf `Support::Fixture::Promoted` of `Flow::Test::RouteState`; the parent
//!   router contract applies.

/// Generates corroboration, clears the fixture route gap and promotes the
/// observed surface through `Promotion::Fn`, returning the promoted target.
pub fn Fn() -> (TempDir, PathBuf) {

	let (Temp, Dir) = crate::Support::Fixture::Fixture::Fn();

	crate::Support::Fixture::Write::Fn(
		&Dir,

		"Corroboration.json",

		&json!([
			{
				"Agree": true,
				"Independent": true,
				"Sources": ["replay:Replay.json", "oracle:Test/Configuration"],
				"Surface": "VSCodeAPI/observed",
				"Witness": "oracle test and replay agree with the probe event",
			},
		]),
	);

	let Coverage_Path = Dir.join("Coverage.json");

	let mut Coverage = JSON::Read::Fn(&Coverage_Path).expect("coverage");

	Coverage["route"]["gap"] = json!([]);

	Coverage["route"]["counts"]["gap"] = json!(0);

	JSON::Write::Fn(&Coverage_Path, &Coverage).expect("write coverage");

	assert_eq!(
		RouteState::Fn::Fn(&Dir).expect("route state")["counts"]["Corroborated"],

		json!(1)
	);

	let Summary = Promotion::Fn(&Dir).expect("promotion");

	assert_eq!(Summary["promoted"], json!(1));

	assert_eq!(Summary["productTile"], json!(1));

	(Temp, Dir)
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
