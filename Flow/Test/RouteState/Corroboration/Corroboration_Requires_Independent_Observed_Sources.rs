//! # Flow::Test::RouteState::Corroboration::Corroboration_Requires_Independent_Observed_Sources: Corroboration_Requires_Independent_Observed_Sources
//!
//! ## Contract
//!
//! - Leaf `Corroboration::Corroboration_Requires_Independent_Observed_Sources`
//!   of `Flow::Test::RouteState`; the parent router contract applies.

/// Proves corroboration needs an independent source and an observed row:
/// non-independent evidence leaves the row `Observed` and classified rows stay
/// `Classified`.
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Fixture::Fixture::Fn();

	crate::Support::Fixture::Write::Fn(
		&Dir,

		"Corroboration.json",

		&json!([
			{
				"Agree": true,
				"Independent": false,
				"Sources": ["static:Policy.json"],
				"Surface": "VSCodeAPI/observed",
				"Witness": "policy row agrees but is not independent",
			},

			{
				"Agree": true,
				"Independent": true,
				"Sources": ["oracle:Test/Configuration", "static:Policy.json"],
				"Surface": "VSCodeAPI/policySkipped",
				"Witness": "oracle test passed but the surface is classified",
			},
		]),
	);

	let Value = RouteState::Fn::Fn(&Dir).expect("route state");

	assert_eq!(Value["counts"]["Corroborated"], json!(0));

	assert_eq!(Value["counts"]["Observed"], json!(1));

	assert_eq!(Value["counts"]["Classified"], json!(3));

	assert_eq!(Value["counts"]["corroborationRows"], json!(2));

	assert_eq!(Value["counts"]["corroborationCorroborated"], json!(0));

	assert_eq!(Value["counts"]["corroborationNotIndependent"], json!(1));

	assert_eq!(Value["counts"]["corroborationDisagreements"], json!(0));

	assert_eq!(Value["states"]["Corroborated"], json!([]));

	assert_eq!(
		Value["corroboration"]["notIndependent"],

		json!(["VSCodeAPI/observed"])
	);

	let Observed = crate::Support::Text::Row::Fn(&Value, "VSCodeAPI/observed");

	assert_eq!(Observed["State"], json!("Observed"));

	assert_eq!(Observed["Corroborated"], json!(false));

	assert_eq!(Observed["Corroboration"]["Independent"], json!(false));

	assert_eq!(Observed["Witness"], json!(null));

	let Skipped =
		crate::Support::Text::Row::Fn(&Value, "VSCodeAPI/policySkipped");

	assert_eq!(Skipped["State"], json!("Classified"));

	assert_eq!(Skipped["Corroborated"], json!(false));

	assert_eq!(Skipped["Witness"], json!("reaches openExternal"));

	RouteState::Check::Fn(&Dir).expect("ledger check");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
