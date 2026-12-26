//! # Policy::Test::Policy::Routes::RefusesMalformedDictionary: RefusesMalformedDictionary
//!
//! ## Contract
//!
//! - Leaf `Routes::RefusesMalformedDictionary` of `Policy::Test::Policy`; the
//!   parent router contract applies.

#[test]
fn Fn() {

	let Out = tempfile::tempdir().expect("temp out");

	std::fs::write(Out.path().join("Dictionary.json"), "{ not json")
		.expect("write malformed Dictionary.json");

	let Error = Policy::Policy::Fn(&crate::Support::Editor::Fn(), Out.path())
		.expect_err("malformed Dictionary.json must refuse");

	assert!(
		Error.contains("Dictionary_Invalid")
			&& Error.contains("Dictionary.json"),

		"unexpected refusal: {}",

		Error
	);
}

use std::path::{Path, PathBuf};

use serde_json::Value;
