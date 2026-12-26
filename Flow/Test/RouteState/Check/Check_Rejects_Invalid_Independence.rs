//! # Flow::Test::RouteState::Check::Check_Rejects_Invalid_Independence: Check_Rejects_Invalid_Independence
//!
//! ## Contract
//!
//! - Leaf `Check::Check_Rejects_Invalid_Independence` of
//!   `Flow::Test::RouteState`; the parent router contract applies.

/// Proves `Check` refuses a `Corroborated` row whose evidence loses family
/// independence or claims independence without agreement.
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
				"Witness": "oracle and policy agree",
			},
		]),
	);

	RouteState::Fn::Fn(&Dir).expect("ledger");

	RouteState::Check::Fn(&Dir).expect("check");

	let Path = Dir.join("RouteState.json");

	let mut Value = JSON::Read::Fn(&Path).expect("read ledger");

	{
		Value
			.get_mut("surfaces")
			.and_then(|Item| Item.as_array_mut())
			.expect("surfaces")
			.iter_mut()
			.find(|Item| Item["Surface"].as_str() == Some("VSCodeAPI/observed"))
			.expect("observed row")["Corroboration"]["Sources"] =
			json!(["Policy.json", "Unobservable.json"]);
	}

	JSON::Write::Fn(&Path, &Value).expect("write ledger");

	let Error =
		RouteState::Check::Fn(&Dir).expect_err("must refuse same family");

	assert!(Error.contains("Independent_Requires_Two_Families"), "{Error}");

	{
		let Rows = Value
			.get_mut("surfaces")
			.and_then(|Item| Item.as_array_mut())
			.expect("surfaces");

		let Observed = Rows
			.iter_mut()
			.find(|Item| Item["Surface"].as_str() == Some("VSCodeAPI/observed"))
			.expect("observed row");

		Observed["Corroboration"]["Sources"] =
			json!(["oracle:Test/Configuration", "static:Policy.json"]);

		Observed["Corroboration"]["Agree"] = json!(false);
	}

	JSON::Write::Fn(&Path, &Value).expect("write ledger");

	let Error = RouteState::Check::Fn(&Dir)
		.expect_err("must refuse independent without agreement");

	assert!(Error.contains("Independent_Requires_Agree"), "{Error}");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
