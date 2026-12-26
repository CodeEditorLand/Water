//! # Node::Test::Build::Build::Build_Failure_Resets_Checkout_And_Cleans_Untracked_File: Build_Failure_Resets_Checkout_And_Cleans_Untracked_File
//!
//! ## Contract
//!
//! - Leaf `Build::Build_Failure_Resets_Checkout_And_Cleans_Untracked_File` of
//!   `Node::Test::Build`; the parent router contract applies.

/// Proves a failing `./configure` returns `Configure_Failed` and still resets
/// the checkout and removes `lib/surveyor.js`.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Repo = Root.path().join("node");

	let (Realm, Execution) = crate::Support::Repo::Fixture::Fn(
		&Repo,

		crate::Support::Consts::CONFIGURE::Const,
	);

	assert_eq!(
		Node::Build::Fn::Fn(
			&Repo,

			&crate::Support::Files::Patch::Fn(),

			&Root.path().join("prefix")
		),

		Err("Configure_Failed".to_string())
	);

	assert!(
		!Repo.join("lib/surveyor.js").is_file(),

		"failed build left lib/surveyor.js behind"
	);

	assert_eq!(
		std::fs::read_to_string(Repo.join("lib/internal/bootstrap/realm.js"))
			.expect("read realm"),

		Realm
	);

	assert_eq!(
		std::fs::read_to_string(
			Repo.join("lib/internal/process/pre_execution.js")
		)
		.expect("read pre_execution"),

		Execution
	);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
