//! # Flow::Test::RouteState::Inputs::Optional_Inputs_Are_Accepted: Optional_Inputs_Are_Accepted
//!
//! ## Contract
//!
//! - Leaf `Inputs::Optional_Inputs_Are_Accepted` of `Flow::Test::RouteState`;
//!   the parent router contract applies.

/// Proves `Unobservable.json` and `Policy.json` are optional.
#[test]
fn Fn() {

	let Temp = tempfile::tempdir().expect("tempdir");

	let Dir = Temp.path();

	crate::Support::Fixture::Write::Fn(
		Dir,

		"Coverage.json",

		&json!({
			"route": {
				"control": [],
				"declared": ["VSCodeAPI/observed"],
				"gap": [],
				"observed": ["VSCodeAPI/observed"],
				"policyMissing": [],
				"policySkipped": [],
				"unmatched": [],
				"unobservable": [],
			},
			"unmatched": [],
		}),
	);

	let Value = RouteState::Fn::Fn(Dir).expect("ledger");

	assert_eq!(Value["inputs"]["Policy"]["present"], json!(false));

	assert_eq!(Value["inputs"]["Unobservable"]["present"], json!(false));

	assert_eq!(Value["inputs"]["Corroboration"]["present"], json!(false));

	assert_eq!(Value["counts"]["Observed"], json!(1));

	assert_eq!(Value["counts"]["DriverCandidate"], json!(0));

	RouteState::Check::Fn(Dir).expect("check");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
