//! # LibraryExtension::Test::Synthetic::Policy::Policy_Parse_Rejects_Malformed_Input: Policy_Parse_Rejects_Malformed_Input
//!
//! ## Contract
//!
//! - Leaf `Policy::Policy_Parse_Rejects_Malformed_Input` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

#[test]
fn Fn() {

	assert_eq!(
		Build::Policy::Parse_Policy::Fn("{\"surfaces\":[]}")
			.expect("empty policy parses"),

		Vec::new()
	);

	assert!(
		Build::Policy::Parse_Policy::Fn("not json")
			.expect_err("malformed JSON refused")
			.starts_with("Policy_Invalid:")
	);

	assert!(
		Build::Policy::Parse_Policy::Fn("{}")
			.expect_err("missing surfaces refused")
			.starts_with("Policy_Invalid:")
	);

	assert!(
		Build::Policy::Parse_Policy::Fn(
			"{\"surfaces\":[{\"Surface\":\"VSCodeAPI/custom/run\",\"Skip\":\"\
			 yes\"}]}"
		)
		.expect_err("non-boolean Skip refused")
		.starts_with("Policy_Invalid:")
	);

	assert!(
		Build::Policy::Parse_Policy::Fn("{\"surfaces\":[{\"Skip\":true}]}")
			.expect_err("missing Surface refused")
			.starts_with("Policy_Invalid:")
	);

	assert!(
		Build::Policy::Parse_Policy::Fn(
			"{\"surfaces\":[{\"Surface\":\"VSCodeAPI/custom/run\",\"Strategy\"\
			 :\"Bogus\"}]}"
		)
		.expect_err("unknown Strategy refused")
		.starts_with("Policy_Invalid:")
	);

	// Backwards compatibility: a policy without Strategy derives it from the
	// legacy Skip flag.
	let Legacy = Build::Policy::Parse_Policy::Fn(
		"{\"surfaces\":[{\"Surface\":\"VSCodeAPI/legacy/skip\",\"Skip\":true},\
		 {\"Surface\":\"VSCodeAPI/legacy/run\",\"Skip\":false}]}",
	)
	.expect("legacy policy parses");

	assert_eq!(Legacy[0].Strategy, "Skip");

	assert_eq!(Legacy[0].Skip, true);

	assert_eq!(Legacy[1].Strategy, "Fuzz");

	assert_eq!(Legacy[1].Skip, false);
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use LibraryExtension::{Build, Extension as Compiled, Synthetic};

use Schema::Schema::Shape::Model::Struct as Model;
