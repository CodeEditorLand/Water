//! # Policy::Test::Policy::Refuse::RefusesMissingEditor: RefusesMissingEditor
//!
//! ## Contract
//!
//! - Leaf `Refuse::RefusesMissingEditor` of `Policy::Test::Policy`; the parent
//!   router contract applies.

#[test]
fn Fn() {
	let Out = tempfile::tempdir().expect("temp out");

	let Missing = Out.path().join("NoSuchEditor");

	let Error = ::Policy::Policy::Fn(&Missing, Out.path())
		.expect_err("missing Editor must refuse");

	assert!(Error.contains("Editor_Missing"), "unexpected refusal: {}", Error);
}

use std::path::{Path, PathBuf};

use serde_json::Value;
