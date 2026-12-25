//! # Policy::Test::Fixture::Classification::WrapperChainAtoBtoHostIsInteractiveMock: WrapperChainAtoBtoHostIsInteractiveMock
//!
//! ## Contract
//!
//! - Leaf `Classification::WrapperChainAtoBtoHostIsInteractiveMock` of
//!   `Policy::Test::Fixture`; the parent router contract applies.

#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("temp root");

	let Editor = crate::Support::Editor::Fn(Root.path());

	let Out = Root.path().join("Out");

	let Value = ::Policy::Policy::Fn(&Editor, &Out).expect("policy");

	let Row = crate::Support::Surface::Fn(&Value, "VSCodeAPI/workspace/pick");

	assert_eq!(Row["Effect"].as_str(), Some("Interactive"));

	assert_eq!(Row["Strategy"].as_str(), Some("Mock"));

	assert_eq!(Row["Channel"].as_str(), Some("MainThreadQuickOpen"));

	assert_eq!(Row["Skip"].as_bool(), Some(false));

	let Witness:Vec<&str> = Row["Witness"]
		.as_array()
		.expect("witness")
		.iter()
		.filter_map(Value::as_str)
		.collect();

	assert_eq!(Witness.len(), 4, "surface -> A -> B -> host: {:?}", Witness);

	assert_eq!(Witness[0], "VSCodeAPI/workspace/pick");

	assert!(Witness[1].ends_with("#A"), "witness[1] = {}", Witness[1]);

	assert!(Witness[2].ends_with("#B"), "witness[2] = {}", Witness[2]);

	assert_eq!(Witness[3], "ExtHostRPC/MainThreadQuickOpen/$showQuickPick");
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use serde_json::Value;
