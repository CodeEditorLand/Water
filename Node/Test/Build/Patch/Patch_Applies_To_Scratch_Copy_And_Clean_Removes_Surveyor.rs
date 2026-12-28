//! # Node::Test::Build::Patch::Patch_Applies_To_Scratch_Copy_And_Clean_Removes_Surveyor: Patch_Applies_To_Scratch_Copy_And_Clean_Removes_Surveyor
//!
//! ## Contract
//!
//! - Leaf `Patch::Patch_Applies_To_Scratch_Copy_And_Clean_Removes_Surveyor` of
//!   `Node::Test::Build`; the parent router contract applies.

/// Proves the patch applies with git2, `Reset` leaves `lib/surveyor.js`
/// untracked, and `Clean` removes it.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Repo = Root.path().join("node");

	let (Realm, Execution) = crate::Support::Repo::Fixture::Fn(
		&Repo,

		crate::Support::Consts::CONFIGURE::Const,
	);

	Water::Node::Apply::Fn(&Repo, &crate::Support::Files::Patch::Fn())
		.expect("apply patch");

	let Surveyor = Repo.join("lib/surveyor.js");

	assert!(Surveyor.is_file(), "patch did not create lib/surveyor.js");

	assert!(
		std::fs::read_to_string(Repo.join("lib/internal/bootstrap/realm.js"))
			.expect("read patched realm")
			.contains("['surveyor', true, null]"),

		"realm entry missing after apply"
	);

	assert!(
		std::fs::read_to_string(
			Repo.join("lib/internal/process/pre_execution.js"),
		)
		.expect("read patched pre_execution")
		.contains("setupSurveyor();"),

		"pre_execution call missing after apply"
	);

	assert!(
		std::fs::read_to_string(&Surveyor)
			.expect("read surveyor.js")
			.contains("process.dlopen(module, probePath)")
	);

	Water::Node::Reset::Fn(&Repo).expect("reset checkout");

	assert!(
		Surveyor.is_file(),

		"Reset must leave untracked lib/surveyor.js behind"
	);

	assert_eq!(
		std::fs::read_to_string(Repo.join("lib/internal/bootstrap/realm.js"))
			.expect("read reset realm"),

		Realm
	);

	assert_eq!(
		std::fs::read_to_string(
			Repo.join("lib/internal/process/pre_execution.js")
		)
		.expect("read reset pre_execution"),

		Execution
	);

	Node::Build::Clean::Fn(&Repo);

	assert!(!Surveyor.is_file(), "Clean must remove untracked lib/surveyor.js");
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
