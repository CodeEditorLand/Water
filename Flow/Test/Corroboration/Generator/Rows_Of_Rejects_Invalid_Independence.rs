//! # Flow::Test::Corroboration::Generator::Rows_Of_Rejects_Invalid_Independence: Rows_Of_Rejects_Invalid_Independence
//!
//! ## Contract
//!
//! - Leaf `Generator::Rows_Of_Rejects_Invalid_Independence` of
//!   `Flow::Test::Corroboration`; the parent router contract applies.

/// Proves `Rows_Of` refuses `Independent:true` with `Agree:false` and with
/// fewer than two distinct known source lineages.
#[test]
fn Fn() {

	let Cases:Vec<(Value, &str)> = vec![
		(
			json!([
				{
					"Agree": false,
					"Independent": true,
					"Sources": ["oracle:Test/Configuration", "replay:Replay.json"],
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
		let (_Temp, Dir) = crate::Support::Fixture::Fn();

		crate::Support::Write::Fn(&Dir, "Corroboration.json", &Rows);

		let Error =
			Corroboration::Rows_Of::Fn(&Dir, &Dir).expect_err("must refuse");

		assert!(Error.contains(Expected), "expected {Expected} in {Error}");
	}
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Corroboration, RouteState};
