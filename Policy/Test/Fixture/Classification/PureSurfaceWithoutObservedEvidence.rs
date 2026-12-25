//! # Policy::Test::Fixture::Classification::PureSurfaceWithoutObservedEvidence: PureSurfaceWithoutObservedEvidence
//!
//! ## Contract
//!
//! - Leaf `Classification::PureSurfaceWithoutObservedEvidence` of
//!   `Policy::Test::Fixture`; the parent router contract applies.

#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("temp root");

	let Editor = crate::Support::Editor::Fn(Root.path());

	let Out = Root.path().join("Out");

	let Value = ::Policy::Policy::Fn(&Editor, &Out).expect("policy");

	let Row =
		crate::Support::Surface::Fn(&Value, "VSCodeAPI/workspace/observed");

	assert_eq!(Row["Effect"].as_str(), Some("Pure"));

	assert_eq!(Row["Strategy"].as_str(), Some("Fuzz"));

	assert_eq!(Row["Skip"].as_bool(), Some(false));

	assert_eq!(Value["observed"]["present"].as_bool(), Some(false));
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use serde_json::Value;
