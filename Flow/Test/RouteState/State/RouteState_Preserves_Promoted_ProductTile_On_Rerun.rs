//! # Flow::Test::RouteState::State::RouteState_Preserves_Promoted_ProductTile_On_Rerun: RouteState_Preserves_Promoted_ProductTile_On_Rerun
//!
//! ## Contract
//!
//! - Leaf `State::RouteState_Preserves_Promoted_ProductTile_On_Rerun` of
//!   `Flow::Test::RouteState`; the parent router contract applies.

/// Proves rerunning `RouteState::Fn::Fn` after an explicit promotion preserves
/// the promoted `ProductTile` row, its evidence and the promotion history
/// without promoting unpromoted rows.
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Fixture::Promoted::Fn();

	let Promoted_Ledger =
		JSON::Read::Fn(&Dir.join("RouteState.json")).expect("promoted ledger");

	assert_eq!(Promoted_Ledger["counts"]["ProductTile"], json!(1));

	assert_eq!(
		Promoted_Ledger["promotions"].as_array().expect("promotions").len(),

		1
	);

	let Rerun = RouteState::Fn::Fn(&Dir).expect("rerun route state");

	assert_eq!(Rerun["counts"]["total"], json!(6));

	assert_eq!(Rerun["counts"]["ProductTile"], json!(1));

	assert_eq!(Rerun["counts"]["Corroborated"], json!(0));

	assert_eq!(Rerun["counts"]["DriverCandidate"], json!(2));

	assert_eq!(Rerun["counts"]["Classified"], json!(3));

	assert_eq!(Rerun["counts"]["Gap"], json!(0));

	assert_eq!(Rerun["states"]["ProductTile"], json!(["VSCodeAPI/observed"]));

	assert_eq!(Rerun["states"]["Corroborated"], json!([]));

	assert_eq!(Rerun["promotions"], Promoted_Ledger["promotions"]);

	let Observed = crate::Support::Text::Row::Fn(&Rerun, "VSCodeAPI/observed");

	assert_eq!(Observed["State"], json!("ProductTile"));

	assert_eq!(Observed["From"], json!("Corroborated"));

	assert_eq!(Observed["Classification"], json!("Observed"));

	assert_eq!(Observed["Corroborated"], json!(true));

	assert_eq!(Observed["Gate"], json!(true));

	assert_eq!(Observed["Product"], json!(true));

	assert_eq!(
		Observed["Witness"],

		json!("oracle test and replay agree with the probe event")
	);

	assert_eq!(Observed["Corroboration"]["Independent"], json!(true));

	assert_eq!(Observed["Corroboration"]["Agree"], json!(true));

	assert_eq!(
		crate::Support::Text::Row::Fn(&Rerun, "VSCodeAPI/policyCandidate")["State"],

		json!("DriverCandidate")
	);

	assert_eq!(
		crate::Support::Text::Row::Fn(&Rerun, "VSCodeAPI/policySkipped")["State"],

		json!("Classified")
	);

	RouteState::Check::Fn(&Dir).expect("ledger check");

	assert_eq!(Rerun, RouteState::Fn::Fn(&Dir).expect("second rerun"));
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
