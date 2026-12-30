//! # Flow::Test::RouteState::Check::Check_Refuses_DriverCandidate_To_ProductTile_Jump: Check_Refuses_DriverCandidate_To_ProductTile_Jump
//!
//! ## Contract
//!
//! - Leaf `Check::Check_Refuses_DriverCandidate_To_ProductTile_Jump` of
//!   `Flow::Test::RouteState`; the parent router contract applies.

/// Proves `Check` refuses a `DriverCandidate -> ProductTile` jump recorded in
/// the ledger.
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Fixture::Fixture::Fn();

	RouteState::Fn::Fn(&Dir).expect("ledger");

	let Path = Dir.join("RouteState.json");

	let mut Value = JSON::Read::Fn(&Path).expect("read ledger");

	{
		let Rows = Value
			.get_mut("surfaces")
			.and_then(|Item| Item.as_array_mut())
			.expect("surfaces");

		let Candidate = Rows
			.iter_mut()
			.find(|Item| {
				Item["Surface"].as_str() == Some("VSCodeAPI/policyCandidate")
			})
			.expect("candidate row");

		Candidate["State"] = json!("ProductTile");

		Candidate["From"] = json!("DriverCandidate");

		Candidate["Corroborated"] = json!(true);

		Candidate["Gate"] = json!(true);

		Candidate["Product"] = json!(true);
	}

	JSON::Write::Fn(&Path, &Value).expect("write ledger");

	let Error = RouteState::Check::Fn(&Dir).expect_err("must refuse jump");

	assert!(Error.contains("DriverCandidate_To_ProductTile"), "{Error}");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
