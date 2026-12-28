//! # Flow::Test::RouteState::Corroboration::Corroboration_Disagreement_Stays_Gap: Corroboration_Disagreement_Stays_Gap
//!
//! ## Contract
//!
//! - Leaf `Corroboration::Corroboration_Disagreement_Stays_Gap` of
//!   `Flow::Test::RouteState`; the parent router contract applies.

/// Proves an observed row whose corroboration disagrees stays `Gap` with a
/// `Disagreement` classification and witness.
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Fixture::Fixture::Fn();

	crate::Support::Fixture::Write::Fn(
		&Dir,

		"Corroboration.json",

		&json!([
			{
				"Agree": false,
				"Independent": false,
				"Sources": ["oracle:Test/Configuration", "replay:Replay.json"],
				"Surface": "VSCodeAPI/observed",
				"Witness": "oracle result disagrees with the recorded replay",
			},
		]),
	);

	let Value = RouteState::Fn::Fn(&Dir).expect("route state");

	assert_eq!(Value["counts"]["Corroborated"], json!(0));

	assert_eq!(Value["counts"]["Observed"], json!(0));

	assert_eq!(Value["counts"]["ProductTile"], json!(0));

	assert_eq!(Value["counts"]["Gap"], json!(2));

	assert_eq!(Value["counts"]["corroborationRows"], json!(1));

	assert_eq!(Value["counts"]["corroborationCorroborated"], json!(0));

	assert_eq!(Value["counts"]["corroborationDisagreements"], json!(1));

	assert_eq!(Value["counts"]["corroborationDisagreementGaps"], json!(1));

	assert_eq!(Value["states"]["Corroborated"], json!([]));

	assert_eq!(
		Value["states"]["Gap"],

		json!(["VSCodeAPI/gap", "VSCodeAPI/observed"])
	);

	assert_eq!(
		Value["classifications"]["disagreement"],

		json!(["VSCodeAPI/observed"])
	);

	assert_eq!(
		Value["corroboration"]["disagreements"],

		json!(["VSCodeAPI/observed"])
	);

	let Observed = crate::Support::Text::Row::Fn(&Value, "VSCodeAPI/observed");

	assert_eq!(Observed["State"], json!("Gap"));

	assert_eq!(Observed["From"], json!("Observed"));

	assert_eq!(Observed["Classification"], json!("Disagreement"));

	assert_eq!(Observed["Corroborated"], json!(false));

	assert_eq!(Observed["Product"], json!(false));

	assert_eq!(
		Observed["Witness"],

		json!("oracle result disagrees with the recorded replay")
	);

	assert_eq!(Observed["Corroboration"]["Agree"], json!(false));

	RouteState::Check::Fn(&Dir).expect("ledger check");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
