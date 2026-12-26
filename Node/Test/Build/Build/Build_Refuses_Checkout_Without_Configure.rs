//! # Node::Test::Build::Build::Build_Refuses_Checkout_Without_Configure: Build_Refuses_Checkout_Without_Configure
//!
//! ## Contract
//!
//! - Leaf `Build::Build_Refuses_Checkout_Without_Configure` of
//!   `Node::Test::Build`; the parent router contract applies.

/// Proves `Node::Build::Fn::Fn` refuses a directory without `configure` as
/// `Repo_Invalid`.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Prefix = Root.path().join("prefix");

	assert_eq!(
		Node::Build::Fn::Fn(
			Root.path(),

			&crate::Support::Files::Patch::Fn(),

			&Prefix
		),

		Err("Repo_Invalid".to_string())
	);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
