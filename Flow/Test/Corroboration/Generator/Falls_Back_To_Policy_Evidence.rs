//! # Flow::Test::Corroboration::Generator::Falls_Back_To_Policy_Evidence: Falls_Back_To_Policy_Evidence
//!
//! ## Contract
//!
//! - Leaf `Generator::Falls_Back_To_Policy_Evidence` of
//!   `Flow::Test::Corroboration`; the parent router contract applies.

/// Proves `Evidence` is the witness fallback when `Reason` is empty.
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Fixture::Fn();

	crate::Support::Write::Fn(
		&Dir,

		"Policy.json",

		&json!({
			"surfaces": [
				{
					"Effect": "Read",
					"Evidence": [
						"VSCodeAPI/observed => read [fuzz] (evidence witness)",
					],
					"Reason": "",
					"Skip": false,
					"Strategy": "Fuzz",
					"Surface": "VSCodeAPI/observed",
				},
			],
		}),
	);

	let Value = Corroboration::Fn::Fn(&Dir).expect("corroboration");

	let Rows = Value.as_array().expect("array");

	assert_eq!(Rows.len(), 1);

	assert_eq!(
		Rows[0]["Witness"],

		json!("VSCodeAPI/observed => read [fuzz] (evidence witness)")
	);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Corroboration, RouteState};
