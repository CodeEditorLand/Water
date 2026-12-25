//! # Policy::Test::Policy::Routes::MissingDictionaryKeepsShapeRows: MissingDictionaryKeepsShapeRows
//!
//! ## Contract
//!
//! - Leaf `Routes::MissingDictionaryKeepsShapeRows` of `Policy::Test::Policy`;
//!   the parent router contract applies.

#[test]
fn Fn() {
	let Out = tempfile::tempdir().expect("temp out");

	let Value = ::Policy::Policy::Fn(&crate::Support::Editor::Fn(), Out.path())
		.expect("policy");

	let Surfaces = Value["surfaces"].as_array().expect("surfaces array");

	assert_eq!(Surfaces.len(), 543, "370 surfaces + 173 shapes");

	assert!(Surfaces.iter().any(|Row| {
		Row["Surface"]
			.as_str()
			.is_some_and(|Name| Name.starts_with("ExtHostRPC/"))
	}));

	assert!(!Surfaces.iter().any(|Row| {
		Row["Surface"].as_str().is_some_and(|Name| Name.starts_with("Node/"))
	}));
}

use std::path::{Path, PathBuf};

use serde_json::Value;
