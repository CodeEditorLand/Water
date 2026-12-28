//! # Node::Test::Build::Build::Build_Refuses_Missing_Patch_On_Configure_Fixture: Build_Refuses_Missing_Patch_On_Configure_Fixture
//!
//! ## Contract
//!
//! - Leaf `Build::Build_Refuses_Missing_Patch_On_Configure_Fixture` of
//!   `Node::Test::Build`; the parent router contract applies.

/// Proves `Node::Build::Fn::Fn` refuses a missing patch as `Patch_Missing` once
/// `configure` is present.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Repo = Root.path().join("node");

	std::fs::create_dir_all(&Repo).expect("create repo");

	crate::Support::Repo::Write::Fn(
		&Repo,

		"configure",

		crate::Support::Consts::CONFIGURE::Const,
	);

	crate::Support::Repo::Commit::Fn(
		&Repo,

		&[("configure", crate::Support::Consts::CONFIGURE::Const)],
	);

	assert_eq!(
		Node::Build::Fn::Fn(
			&Repo,

			&Root.path().join("missing.patch"),

			&Root.path().join("prefix")
		),

		Err("Patch_Missing".to_string())
	);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
