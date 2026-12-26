//! # Flow::Test::Corroboration::Support::Fixture: Fixture

//! ## Contract
//!
//! - Leaf `Support::Fixture` of `Flow::Test::Corroboration`; the parent router
//!   contract applies.

/// Builds a target fixture with one policy-backed observed surface, one
/// observed surface without a Policy row, one Policy-only surface and an
/// events ledger.
pub fn Fn() -> (TempDir, PathBuf) {

	let Temp = tempfile::tempdir().expect("tempdir");

	let Dir = Temp.path().to_path_buf();

	crate::Support::Write::Fn(
		&Dir,

		"Coverage.json",

		&json!({
			"route": {
				"control": [],
				"declared": [
					"VSCodeAPI/noPolicy",
					"VSCodeAPI/observed",
				],
				"gap": [],
				"observed": [
					"VSCodeAPI/noPolicy",
					"VSCodeAPI/observed",
				],
				"policyMissing": [],
				"policySkipped": [],
				"unmatched": [],
				"unobservable": [],
			},
			"unmatched": [],
		}),
	);

	crate::Support::Write::Fn(
		&Dir,

		"Policy.json",

		&json!({
			"surfaces": [
				{
					"Effect": "Read",
					"Evidence": [
						"VSCodeAPI/observed => read [fuzz] (observed via probe)",
					],
					"Reason": "observed via probe",
					"Skip": false,
					"Strategy": "Fuzz",
					"Surface": "VSCodeAPI/observed",
				},
				{
					"Effect": "Read",
					"Reason": "source candidate",
					"Skip": false,
					"Strategy": "Fuzz",
					"Surface": "VSCodeAPI/policyOnly",
				},
			],
		}),
	);

	crate::Support::Write::Fn(
		&Dir,

		"Harness/Events.json",

		&json!({
			"events": [
				{
					"Port": "VSCodeAPI/observed",
				},
			],
		}),
	);

	(Temp, Dir)
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Corroboration, RouteState};
