//! # Policy::Test::Fixture::Classification::ObservedPermutationInvariance: ObservedPermutationInvariance
//!
//! ## Contract
//!
//! - Leaf `Classification::ObservedPermutationInvariance` of
//!   `Policy::Test::Fixture`; the parent router contract applies.

#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp root");

	let Editor = crate::Support::Editor::Fn(Root.path());

	let Event_Pick = r#"{"Port":"VSCodeAPI/workspace/pick","Stack":["VSCodeAPI/workspace/pick","ExtHostRPC/MainThreadQuickOpen/$showQuickPick"]}"#;

	let Event_Observed = r#"{"Port":"ExtHostRPC/MainThreadBulkEdits/$tryApplyWorkspaceEdit","Stack":["VSCodeAPI/workspace/observed","ExtHostRPC/MainThreadBulkEdits/$tryApplyWorkspaceEdit"]}"#;

	let First = Root.path().join("First");

	crate::Support::Write_Events::Fn(
		&First,

		&format!(r#"{{"events":[{},{}]}}"#, Event_Pick, Event_Observed),
	);

	let Second = Root.path().join("Second");

	crate::Support::Write_Events::Fn(
		&Second,

		&format!(r#"{{"events":[{},{}]}}"#, Event_Observed, Event_Pick),
	);

	let First_Value =
		Policy::Policy::Fn(&Editor, &First).expect("first policy");

	let Second_Value =
		Policy::Policy::Fn(&Editor, &Second).expect("second policy");

	assert_eq!(
		First_Value["surfaces"], Second_Value["surfaces"],

		"surface classifications must be permutation invariant"
	);

	assert_eq!(
		First_Value["counts"], Second_Value["counts"],

		"counts must be permutation invariant"
	);

	assert_eq!(
		crate::Support::Surface::Fn(
			&First_Value,

			"VSCodeAPI/workspace/observed"
		)["Effect"]
			.as_str(),

		Some("Mutating")
	);

	assert_eq!(
		crate::Support::Surface::Fn(
			&Second_Value,

			"VSCodeAPI/workspace/observed"
		)["Effect"]
			.as_str(),

		Some("Mutating")
	);
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use serde_json::Value;
