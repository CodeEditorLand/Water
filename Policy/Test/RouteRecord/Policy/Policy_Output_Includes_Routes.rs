//! # Policy::Test::RouteRecord::Policy::Policy_Output_Includes_Routes: Policy_Output_Includes_Routes
//!
//! ## Contract
//!
//! - Leaf `Policy::Policy_Output_Includes_Routes` of
//!   `Policy::Test::RouteRecord`; the parent router contract applies.

/// Proves `Policy::Policy::Fn` writes the `routes` array without changing the
/// surface partition.
#[test]
fn Fn() {

	let Out = tempfile::tempdir().expect("temp out");

	crate::Support::Write_Dictionary::Fn(Out.path());

	let Value = Policy::Policy::Fn(&crate::Support::Editor::Fn(), Out.path())
		.expect("policy");

	assert_eq!(
		Value["surfaces"].as_array().expect("surfaces").len(),

		550,

		"surface count must stay 550"
	);

	let Routes = Value["routes"].as_array().expect("routes array");

	assert_eq!(
		Routes.len(),

		crate::Support::Expected::Fn(&crate::Support::Summary::Fn(), "total")
			as usize
	);

	let IDs:Vec<&str> =
		Routes.iter().filter_map(|Row| Row["ID"].as_str()).collect();

	assert!(IDs.windows(2).all(|Pair| Pair[0] < Pair[1]));

	for Row in Routes {
		for Key in ["ID", "Kind", "Status", "Strategy", "Reason", "Digest"] {
			assert!(
				Row[Key].as_str().map(|Text| !Text.is_empty()).unwrap_or(false),

				"route row missing {Key}: {Row}"
			);
		}

		assert!(
			Row["Witness"]
				.as_array()
				.map(|Items| !Items.is_empty())
				.unwrap_or(false),

			"route row missing Witness: {Row}"
		);
	}
}

use std::path::PathBuf;

use serde_json::Value;
