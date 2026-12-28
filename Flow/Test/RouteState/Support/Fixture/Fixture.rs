//! # Flow::Test::RouteState::Support::Fixture::Fixture: Fixture

//! ## Contract
//!
//! - Leaf `Support::Fixture::Fixture` of `Flow::Test::RouteState`; the parent
//!   router contract applies.

/// A small target fixture with one observed row, one policy-skipped row, one
/// unobservable row, one control row, one gap row and one Policy-only
/// candidate.
pub fn Fn() -> (TempDir, PathBuf) {

	let Temp = tempfile::tempdir().expect("tempdir");

	let Dir = Temp.path().to_path_buf();

	crate::Support::Fixture::Write::Fn(
		&Dir,

		"Coverage.json",

		&json!({
			"route": {
				"control": ["CDP/switch"],
				"counts": {
					"control": 1,
					"declared": 4,
					"gap": 1,
					"observed": 1,
					"policyMissing": 0,
					"policySkipped": 1,
					"unmatched": 0,
					"unobservable": 1,
				},
				"declared": [
					"VSCodeAPI/observed",
					"VSCodeAPI/policySkipped",
					"ExtHostRPC/unobservable",
					"VSCodeAPI/gap",
				],
				"gap": ["VSCodeAPI/gap"],
				"observed": ["VSCodeAPI/observed"],
				"policyMissing": [],
				"policySkipped": ["VSCodeAPI/policySkipped"],
				"unmatched": [],
				"unobservable": ["ExtHostRPC/unobservable"],
			},
			"unmatched": [],
		}),
	);

	crate::Support::Fixture::Write::Fn(
		&Dir,

		"Policy.json",

		&json!({
			"surfaces": [
				{
					"Effect": "Read",
					"Reason": "observed via probe",
					"Skip": false,
					"Strategy": "Fuzz",
					"Surface": "VSCodeAPI/observed",
				},
				{
					"Effect": "External",
					"Reason": "reaches openExternal",
					"Skip": true,
					"Strategy": "Skip",
					"Surface": "VSCodeAPI/policySkipped",
				},
				{
					"Effect": "Read",
					"Reason": "source candidate",
					"Skip": false,
					"Strategy": "Fuzz",
					"Surface": "VSCodeAPI/policyCandidate",
				},
			],
		}),
	);

	crate::Support::Fixture::Write::Fn(
		&Dir,

		"Unobservable.json",

		&json!([
			{
				"Surface": "ExtHostRPC/unobservable",
				"Witness": "no harness path addresses it",
			},
		]),
	);

	(Temp, Dir)
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
