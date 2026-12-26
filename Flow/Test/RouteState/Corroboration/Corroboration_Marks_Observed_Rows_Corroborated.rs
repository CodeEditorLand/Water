//! # Flow::Test::RouteState::Corroboration::Corroboration_Marks_Observed_Rows_Corroborated: Corroboration_Marks_Observed_Rows_Corroborated
//!
//! ## Contract
//!
//! - Leaf `Corroboration::Corroboration_Marks_Observed_Rows_Corroborated` of
//!   `Flow::Test::RouteState`; the parent router contract applies.

/// Proves an observed row with an independent agreeing corroboration row
/// becomes `Corroborated`, never `ProductTile`.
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
				"Sources": ["replay:Replay.json", "oracle:Test/Configuration"],
				"Surface": "VSCodeAPI/observed",
				"Witness": "oracle test and replay agree with the probe event",
			},
		]),
	);

	let Value = RouteState::Fn::Fn(&Dir).expect("route state");

	assert_eq!(Value["counts"]["Corroborated"], json!(1));

	assert_eq!(Value["counts"]["Observed"], json!(0));

	assert_eq!(Value["counts"]["ProductTile"], json!(0));

	assert_eq!(Value["counts"]["Gap"], json!(1));

	assert_eq!(Value["counts"]["corroborationRows"], json!(1));

	assert_eq!(Value["counts"]["corroborationCorroborated"], json!(1));

	assert_eq!(Value["counts"]["corroborationDisagreements"], json!(0));

	assert_eq!(Value["counts"]["corroborationDisagreementGaps"], json!(0));

	assert_eq!(Value["counts"]["corroborationNotIndependent"], json!(0));

	assert_eq!(Value["states"]["Corroborated"], json!(["VSCodeAPI/observed"]));

	assert_eq!(Value["states"]["Observed"], json!([]));

	assert_eq!(Value["states"]["ProductTile"], json!([]));

	assert_eq!(Value["inputs"]["Corroboration"]["present"], json!(true));

	assert_eq!(Value["inputs"]["Corroboration"]["rows"], json!(1));

	assert_eq!(Value["corroboration"]["rows"], json!(1));

	assert_eq!(Value["corroboration"]["disagreements"], json!([]));

	let Observed = crate::Support::Text::Row::Fn(&Value, "VSCodeAPI/observed");

	assert_eq!(Observed["State"], json!("Corroborated"));

	assert_eq!(Observed["From"], json!("Observed"));

	assert_eq!(Observed["Classification"], json!("Observed"));

	assert_eq!(Observed["Corroborated"], json!(true));

	assert_eq!(Observed["Gate"], json!(false));

	assert_eq!(Observed["Product"], json!(false));

	assert_eq!(
		Observed["Witness"],

		json!("oracle test and replay agree with the probe event")
	);

	assert_eq!(
		Observed["Corroboration"]["Sources"],

		json!(["oracle:Test/Configuration", "replay:Replay.json"])
	);

	assert_eq!(Observed["Corroboration"]["Independent"], json!(true));

	assert_eq!(Observed["Corroboration"]["Agree"], json!(true));

	assert_eq!(Value["promotions"], json!([]));

	let Detail = RouteState::Check::Fn(&Dir).expect("ledger check");

	assert!(Detail.contains("Corroborated 1"), "{Detail}");

	assert!(Detail.contains("ProductTile 0"), "{Detail}");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
