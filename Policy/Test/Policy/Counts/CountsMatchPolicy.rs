//! # Policy::Test::Policy::Counts::CountsMatchPolicy: CountsMatchPolicy
//!
//! ## Contract
//!
//! - Leaf `Counts::CountsMatchPolicy` of `Policy::Test::Policy`; the parent
//!   router contract applies.

#[test]
fn Fn() {

	let Out = tempfile::tempdir().expect("temp out");

	crate::Support::Write_Dictionary::Fn(Out.path());

	let Value = Policy::Policy::Fn(&crate::Support::Editor::Fn(), Out.path())
		.expect("policy");

	assert_eq!(
		Value["surfaces"].as_array().expect("surfaces array").len(),

		550,

		"total surfaces"
	);

	let Counts = &Value["counts"];

	assert_eq!(crate::Support::Count::Fn(Counts, "total"), 550);

	assert_eq!(crate::Support::Count::Fn(Counts, "skip"), 1);

	let Effects = &Counts["effects"];

	assert_eq!(crate::Support::Count::Fn(Effects, "pure"), 220);

	assert_eq!(crate::Support::Count::Fn(Effects, "read"), 318);

	assert_eq!(crate::Support::Count::Fn(Effects, "mutating"), 2);

	assert_eq!(crate::Support::Count::Fn(Effects, "notify"), 4);

	assert_eq!(crate::Support::Count::Fn(Effects, "interactive"), 5);

	assert_eq!(crate::Support::Count::Fn(Effects, "external"), 1);

	let Strategies = &Counts["strategies"];

	assert_eq!(crate::Support::Count::Fn(Strategies, "fuzz"), 542);

	assert_eq!(crate::Support::Count::Fn(Strategies, "sandbox"), 2);

	assert_eq!(crate::Support::Count::Fn(Strategies, "mock"), 5);

	assert_eq!(crate::Support::Count::Fn(Strategies, "skip"), 1);
}

use std::path::{Path, PathBuf};

use serde_json::Value;
