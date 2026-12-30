//! # Flow::Test::RouteState::Inputs::Resolves_Target_Subdirectory: Resolves_Target_Subdirectory
//!
//! ## Contract
//!
//! - Leaf `Inputs::Resolves_Target_Subdirectory` of `Flow::Test::RouteState`;
//!   the parent router contract applies.

/// Proves a Water root resolves to its `Target/` directory.
#[test]
fn Fn() {

	let Temp = tempfile::tempdir().expect("tempdir");

	let Root = Temp.path();

	let Target = Root.join("Target");

	std::fs::create_dir_all(&Target).expect("target dir");

	crate::Support::Fixture::Write::Fn(
		&Target,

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

	assert_eq!(
		RouteState::Fn::Fn(Root).expect("ledger")["counts"]["Observed"],

		json!(1)
	);

	assert!(Target.join("RouteState.json").is_file());

	assert!(!Root.join("RouteState.json").is_file());
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
