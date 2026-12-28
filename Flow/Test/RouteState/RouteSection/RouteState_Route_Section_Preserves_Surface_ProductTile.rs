//! # Flow::Test::RouteState::RouteSection::RouteState_Route_Section_Preserves_Surface_ProductTile: RouteState_Route_Section_Preserves_Surface_ProductTile
//!
//! ## Contract
//!
//! - Leaf `RouteSection::RouteState_Route_Section_Preserves_Surface_ProductTile` of `Flow::Test::RouteState`; the parent router contract applies.

/// Proves rerunning `RouteState::Fn::Fn` keeps a promoted surface `ProductTile`
/// while the full route section is rebuilt, and the ledger stays valid.
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Fixture::Promoted::Fn();

	let Value = RouteState::Fn::Fn(&Dir).expect("route state");

	assert_eq!(Value["counts"]["ProductTile"], json!(1));

	assert_eq!(Value["states"]["ProductTile"], json!(["VSCodeAPI/observed"]));

	assert_eq!(
		Value["routeCounts"],

		json!({
			"Classified": 999,
			"DriverCandidate": 172,
			"ProductTile": 4,
			"total": crate::Support::Text::Route_Total::Fn(),
		})
	);

	assert_eq!(
		crate::Support::Text::Row::Fn(&Value, "VSCodeAPI/observed")["State"],

		json!("ProductTile")
	);

	assert_eq!(
		crate::Support::Text::Row::Fn(&Value, "VSCodeAPI/observed")["Product"],

		json!(true)
	);

	assert_eq!(
		crate::Support::Text::Row::Fn(&Value, "VSCodeAPI/policyCandidate")["State"],

		json!("DriverCandidate")
	);

	RouteState::Check::Fn(&Dir).expect("ledger check");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
