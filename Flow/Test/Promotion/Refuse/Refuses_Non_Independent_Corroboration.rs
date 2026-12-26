//! # Flow::Test::Promotion::Refuse::Refuses_Non_Independent_Corroboration: Refuses_Non_Independent_Corroboration
//!
//! ## Contract
//!
//! - Leaf `Refuse::Refuses_Non_Independent_Corroboration` of
//!   `Flow::Test::Promotion`; the parent router contract applies.

/// Proves non-independent corroboration evidence is refused.
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Fixture::Fn();

	crate::Support::Write::Fn(
		&Dir,

		"Corroboration.json",

		&json!([
			{
				"Agree": true,
				"Independent": false,
				"Sources": ["Policy.json"],
				"Surface": "VSCodeAPI/observed",
				"Witness": "policy only",
			},
		]),
	);

	assert_eq!(
		RouteState::Fn::Fn(&Dir).expect("route state")["counts"]["Observed"],

		json!(1)
	);

	let Error = Promotion::Fn(&Dir).expect_err("non-independent");

	assert!(Error.contains("Corroboration_Not_Independent"), "{Error}");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Corroboration, Promotion, RouteState};
