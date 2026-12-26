//! # Policy::Test::Fixture::Classification::ObservedStackEdgeChangesClassification: ObservedStackEdgeChangesClassification
//!
//! ## Contract
//!
//! - Leaf `Classification::ObservedStackEdgeChangesClassification` of
//!   `Policy::Test::Fixture`; the parent router contract applies.

#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp root");

	let Editor = crate::Support::Editor::Fn(Root.path());

	let Out = Root.path().join("Out");

	crate::Support::Write_Events::Fn(
		&Out,

		r#"{"events":[{"Port":"ExtHostRPC/MainThreadBulkEdits/$tryApplyWorkspaceEdit","Stack":["VSCodeAPI/workspace/observed","ExtHostRPC/MainThreadBulkEdits/$tryApplyWorkspaceEdit"]}]}"#,
	);

	let Value = Policy::Policy::Fn(&Editor, &Out).expect("policy");

	let Row =
		crate::Support::Surface::Fn(&Value, "VSCodeAPI/workspace/observed");

	assert_eq!(Row["Effect"].as_str(), Some("Mutating"));

	assert_eq!(Row["Strategy"].as_str(), Some("Sandbox"));

	assert_eq!(Row["Channel"].as_str(), Some("MainThreadBulkEdits"));

	assert_eq!(Row["Skip"].as_bool(), Some(false));

	assert_eq!(Value["observed"]["present"].as_bool(), Some(true));

	assert_eq!(Value["observed"]["events"].as_u64(), Some(1));

	assert!(
		Value["observed"]["edges"].as_u64().unwrap_or(0) >= 1,

		"observed edges: {}",

		Value["observed"]
	);
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use serde_json::Value;
