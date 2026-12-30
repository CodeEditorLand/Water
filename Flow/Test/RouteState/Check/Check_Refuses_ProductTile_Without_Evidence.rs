//! # Flow::Test::RouteState::Check::Check_Refuses_ProductTile_Without_Evidence: Check_Refuses_ProductTile_Without_Evidence
//!
//! ## Contract
//!
//! - Leaf `Check::Check_Refuses_ProductTile_Without_Evidence` of
//!   `Flow::Test::RouteState`; the parent router contract applies.

/// Proves `Check` accepts the generated ledger and refuses a `ProductTile` row
/// without corroboration and gate.
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Fixture::Fixture::Fn();

	RouteState::Fn::Fn(&Dir).expect("ledger");

	RouteState::Check::Fn(&Dir).expect("check");

	let Path = Dir.join("RouteState.json");

	let mut Value = JSON::Read::Fn(&Path).expect("read ledger");

	{
		let Rows = Value
			.get_mut("surfaces")
			.and_then(|Item| Item.as_array_mut())
			.expect("surfaces");

		let Observed = Rows
			.iter_mut()
			.find(|Item| Item["Surface"].as_str() == Some("VSCodeAPI/observed"))
			.expect("observed row");

		Observed["State"] = json!("ProductTile");

		Observed["From"] = json!("Corroborated");

		Observed["Corroborated"] = json!(false);

		Observed["Gate"] = json!(false);

		Observed["Product"] = json!(true);
	}

	JSON::Write::Fn(&Path, &Value).expect("write ledger");

	let Error = RouteState::Check::Fn(&Dir).expect_err("must refuse product");

	assert!(
		Error.contains("ProductTile_Requires_Corroboration_And_Gate"),

		"{Error}"
	);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
