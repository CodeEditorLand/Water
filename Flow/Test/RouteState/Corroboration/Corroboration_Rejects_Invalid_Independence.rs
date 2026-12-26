//! # Flow::Test::RouteState::Corroboration::Corroboration_Rejects_Invalid_Independence: Corroboration_Rejects_Invalid_Independence
//!
//! ## Contract
//!
//! - Leaf `Corroboration::Corroboration_Rejects_Invalid_Independence` of
//!   `Flow::Test::RouteState`; the parent router contract applies.

/// Proves `RouteState::Fn::Fn` refuses `Independent:true` with `Agree:false`
/// and with same-family sources (Harness+Replay, Policy+Unobservable).
#[test]
fn Fn() {

	let Cases:Vec<(Value, &str)> = vec![
		(
			json!([
				{
					"Agree": false,
					"Independent": true,
					"Sources": ["oracle:Test/Configuration", "static:Policy.json"],
					"Surface": "VSCodeAPI/observed",
					"Witness": "independent without agreement",
				},
			]),

			"Independent_Requires_Agree",
		),

		(
			json!([
				{
					"Agree": true,
					"Independent": true,
					"Sources": ["Harness/Events.json", "Replay.json"],
					"Surface": "VSCodeAPI/observed",
					"Witness": "same probe lineage",
				},
			]),

			"Independent_Requires_Two_Families",
		),

		(
			json!([
				{
					"Agree": true,
					"Independent": true,
					"Sources": ["Policy.json", "Unobservable.json"],
					"Surface": "VSCodeAPI/observed",
					"Witness": "same static lineage",
				},
			]),

			"Independent_Requires_Two_Families",
		),
	];

	for (Rows, Expected) in Cases {
		let (_Temp, Dir) = crate::Support::Fixture::Fixture::Fn();

		crate::Support::Fixture::Write::Fn(&Dir, "Corroboration.json", &Rows);

		let Error = RouteState::Fn::Fn(&Dir).expect_err("must refuse");

		assert!(Error.contains(Expected), "expected {Expected} in {Error}");
	}
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
