//! # Policy::Test::Fixture::Corroborate::Policy_Writes_Corroboration_Evidence: Policy_Writes_Corroboration_Evidence
//!
//! ## Contract
//!
//! - Leaf `Corroborate::Policy_Writes_Corroboration_Evidence` of
//!   `Policy::Test::Fixture`; the parent router contract applies.

/// Proves `Policy.json` carries the corroboration rows with camelCase keys.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp root");

	let Editor = crate::Support::Editor_With_Tests::Fn(Root.path());

	let Out = Root.path().join("Out");

	let Value = Policy::Policy::Fn(&Editor, &Out).expect("policy");

	let Corroboration =
		Value["corroboration"].as_array().expect("corroboration array");

	assert_eq!(
		Corroboration.len(),

		Policy::Corroborate::Fn::Fn(&Editor).expect("corroboration").len()
	);

	for Row in Corroboration {
		for Key in
			["file", "line", "column", "start", "end", "kind", "name", "text"]
		{
			assert!(
				Row.get(Key).is_some(),

				"missing corroboration key {Key} in {Row}"
			);
		}

		assert!(Row["line"].as_u64().unwrap_or(0) >= 1);

		assert!(Row["kind"].as_str().is_some_and(|Kind| {
			Kind == "Interactive" || Kind == "Skip" || Kind == "Mock"
		}));
	}

	assert_eq!(
		Hosted::JSON::Read::Fn(&Out.join("Policy.json"))
			.expect("Policy.json valid")["corroboration"],

		Value["corroboration"]
	);
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use serde_json::Value;
