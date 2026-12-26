//! # Flow::Test::RouteState::Check::Check_Refuses_Corroboration_Violations: Check_Refuses_Corroboration_Violations
//!
//! ## Contract
//!
//! - Leaf `Check::Check_Refuses_Corroboration_Violations` of
//!   `Flow::Test::RouteState`; the parent router contract applies.

/// Proves `Check` refuses a `Corroborated` row without recorded evidence and a
/// `Disagreement` row outside `Gap`.
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Fixture::Fixture::Fn();

	crate::Support::Fixture::Write::Fn(
		&Dir,

		"Corroboration.json",

		&json!([
			{
				"Agree": true,
				"Independent": true,
				"Sources": ["oracle:Test/Configuration", "static:Policy.json"],
				"Surface": "VSCodeAPI/observed",
				"Witness": "oracle test passed",
			},
		]),
	);

	RouteState::Fn::Fn(&Dir).expect("ledger");

	RouteState::Check::Fn(&Dir).expect("check");

	let Path = Dir.join("RouteState.json");

	let mut Missing_Evidence = JSON::Read::Fn(&Path).expect("read ledger");

	{
		Missing_Evidence
			.get_mut("surfaces")
			.and_then(|Item| Item.as_array_mut())
			.expect("surfaces")
			.iter_mut()
			.find(|Item| Item["Surface"].as_str() == Some("VSCodeAPI/observed"))
			.expect("observed row")["Corroboration"] = json!(null);
	}

	JSON::Write::Fn(&Path, &Missing_Evidence).expect("write ledger");

	let Error =
		RouteState::Check::Fn(&Dir).expect_err("must refuse missing evidence");

	assert!(Error.contains("Corroborated_Requires_Evidence"), "{Error}");

	let (_Temp_B, Dir_B) = crate::Support::Fixture::Fixture::Fn();

	crate::Support::Fixture::Write::Fn(
		&Dir_B,

		"Corroboration.json",

		&json!([
			{
				"Agree": false,
				"Independent": false,
				"Sources": ["oracle:Test/Configuration", "static:Policy.json"],
				"Surface": "VSCodeAPI/observed",
				"Witness": "oracle disagrees",
			},
		]),
	);

	RouteState::Fn::Fn(&Dir_B).expect("ledger");

	let Path_B = Dir_B.join("RouteState.json");

	let mut Disagreement = JSON::Read::Fn(&Path_B).expect("read ledger");

	{
		Disagreement
			.get_mut("surfaces")
			.and_then(|Item| Item.as_array_mut())
			.expect("surfaces")
			.iter_mut()
			.find(|Item| Item["Surface"].as_str() == Some("VSCodeAPI/observed"))
			.expect("observed row")["State"] = json!("Observed");
	}

	JSON::Write::Fn(&Path_B, &Disagreement).expect("write ledger");

	let Error = RouteState::Check::Fn(&Dir_B)
		.expect_err("must refuse disagreement outside gap");

	assert!(Error.contains("Disagreement_Requires_Gap"), "{Error}");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
