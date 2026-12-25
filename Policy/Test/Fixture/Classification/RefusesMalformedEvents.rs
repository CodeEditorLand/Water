//! # Policy::Test::Fixture::Classification::RefusesMalformedEvents: RefusesMalformedEvents
//!
//! ## Contract
//!
//! - Leaf `Classification::RefusesMalformedEvents` of `Policy::Test::Fixture`;
//!   the parent router contract applies.

#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("temp root");

	let Editor = crate::Support::Editor::Fn(Root.path());

	let Invalid_JSON = Root.path().join("InvalidJSON");

	crate::Support::Write_Events::Fn(&Invalid_JSON, "{ not json");

	let Error = ::Policy::Policy::Fn(&Editor, &Invalid_JSON)
		.expect_err("invalid JSON must refuse");

	assert!(Error.contains("Events_Invalid"), "unexpected refusal: {}", Error);

	let Invalid_Row = Root.path().join("InvalidRow");

	crate::Support::Write_Events::Fn(&Invalid_Row, r#"{"events":[1]}"#);

	let Error = ::Policy::Policy::Fn(&Editor, &Invalid_Row)
		.expect_err("non-object event row must refuse");

	assert!(
		Error.contains("Events_Invalid") && Error.contains("not an object"),
		"unexpected refusal: {}",
		Error
	);

	let Invalid_Stack = Root.path().join("InvalidStack");

	crate::Support::Write_Events::Fn(
		&Invalid_Stack,
		r#"{"events":[{"Port":"VSCodeAPI/workspace/pick","Stack":"bad"}]}"#,
	);

	let Error = ::Policy::Policy::Fn(&Editor, &Invalid_Stack)
		.expect_err("non-array Stack must refuse");

	assert!(
		Error.contains("Events_Invalid")
			&& Error.contains("Stack is not an array"),
		"unexpected refusal: {}",
		Error
	);
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use serde_json::Value;
