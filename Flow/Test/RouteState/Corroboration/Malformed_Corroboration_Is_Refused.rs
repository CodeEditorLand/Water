//! # Flow::Test::RouteState::Corroboration::Malformed_Corroboration_Is_Refused: Malformed_Corroboration_Is_Refused
//!
//! ## Contract
//!
//! - Leaf `Corroboration::Malformed_Corroboration_Is_Refused` of
//!   `Flow::Test::RouteState`; the parent router contract applies.

/// Proves malformed `Corroboration.json` files and rows are refused.
#[test]
fn Fn() {

	let Cases:Vec<(Value, &str)> = vec![
		(
			json!([
				{
					"Agree": true,
					"Independent": true,
					"Sources": [],
					"Surface": "VSCodeAPI/observed",
					"Witness": "empty sources",
				},
			]),

			"has empty `Sources`",
		),

		(
			json!([
				{
					"Agree": true,
					"Independent": true,
					"Sources": [""],
					"Surface": "VSCodeAPI/observed",
					"Witness": "empty source name",
				},
			]),

			"`Sources` must contain non-empty strings",
		),

		(
			json!([
				{
					"Agree": true,
					"Sources": ["oracle:Test/Configuration"],
					"Surface": "VSCodeAPI/observed",
					"Witness": "missing independent",
				},
			]),

			"missing boolean `Independent`",
		),

		(
			json!([
				{
					"Agree": "yes",
					"Independent": true,
					"Sources": ["oracle:Test/Configuration"],
					"Surface": "VSCodeAPI/observed",
					"Witness": "non-boolean agree",
				},
			]),

			"missing boolean `Agree`",
		),

		(
			json!([
				{
					"Agree": true,
					"Independent": true,
					"Sources": ["oracle:Test/Configuration"],
					"Surface": "VSCodeAPI/observed",
				},
			]),

			"missing non-empty string `Witness`",
		),

		(
			json!([
				{
					"Agree": true,
					"Independent": true,
					"Sources": ["oracle:Test/Configuration", "static:Policy.json"],
					"Surface": "VSCodeAPI/observed",
					"Witness": "first",
				},

				{
					"Agree": true,
					"Independent": true,
					"Sources": ["oracle:Test/Configuration", "static:Policy.json"],
					"Surface": "VSCodeAPI/observed",
					"Witness": "second",
				},
			]),

			"duplicate corroboration `Surface`",
		),

		(
			json!({
				"rows": [],
			}),

			"expected an array of corroboration rows",
		),
	];

	for (Rows, Expected) in Cases {
		let (_Temp, Dir) = crate::Support::Fixture::Fixture::Fn();

		crate::Support::Fixture::Write::Fn(&Dir, "Corroboration.json", &Rows);

		let Error = RouteState::Fn::Fn(&Dir).expect_err("must refuse");

		assert!(Error.contains(Expected), "expected {Expected} in {Error}");
	}
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
