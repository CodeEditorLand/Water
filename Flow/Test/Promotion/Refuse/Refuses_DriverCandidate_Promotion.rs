//! # Flow::Test::Promotion::Refuse::Refuses_DriverCandidate_Promotion: Refuses_DriverCandidate_Promotion
//!
//! ## Contract
//!
//! - Leaf `Refuse::Refuses_DriverCandidate_Promotion` of
//!   `Flow::Test::Promotion`; the parent router contract applies.

/// Proves a corroboration row for a `DriverCandidate` surface is refused
/// through `Promote`'s no-jump rule.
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
					"Surface": "VSCodeAPI/policyCandidate",
				},
			],
		}),
	);

	crate::Support::Write::Fn(
		&Dir,

		"Corroboration.json",

		&json!([
			{
				"Agree": true,
				"Independent": true,
				"Sources": ["Harness/Events.json", "Policy.json"],
				"Surface": "VSCodeAPI/policyCandidate",
				"Witness": "source candidate",
			},
		]),
	);

	assert_eq!(
		crate::Support::Row::Fn(
			&RouteState::Fn::Fn(&Dir).expect("route state"),

			"VSCodeAPI/policyCandidate"
		)["State"],

		json!("DriverCandidate")
	);

	let Error = Promotion::Fn(&Dir).expect_err("candidate jump");

	assert!(Error.contains("DriverCandidate_To_ProductTile"), "{Error}");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Corroboration, Promotion, RouteState};
