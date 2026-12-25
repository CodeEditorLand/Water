//! # Policy::Test::Policy::Output::DeterminismByteIdentical: DeterminismByteIdentical
//!
//! ## Contract
//!
//! - Leaf `Output::DeterminismByteIdentical` of `Policy::Test::Policy`; the
//!   parent router contract applies.

#[test]
fn Fn() {
	let First = tempfile::tempdir().expect("first out");

	let Second = tempfile::tempdir().expect("second out");

	::Policy::Policy::Fn(&crate::Support::Editor::Fn(), First.path())
		.expect("first policy");

	::Policy::Policy::Fn(&crate::Support::Editor::Fn(), Second.path())
		.expect("second policy");

	assert_eq!(
		std::fs::read(First.path().join("Policy.json"))
			.expect("first Policy.json"),
		std::fs::read(Second.path().join("Policy.json"))
			.expect("second Policy.json"),
		"two runs must be byte-identical"
	);
}

use std::path::{Path, PathBuf};

use serde_json::Value;
