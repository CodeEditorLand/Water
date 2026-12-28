//! # Node::Test::Build::Support::Repo::Fixture: Fixture

//! ## Contract
//!
//! - Leaf `Support::Repo::Fixture` of `Node::Test::Build`; the parent router
//!   contract applies.

/// Writes and commits a scratch Node checkout with `Configure` as an
/// executable `configure`; returns the realm and execution texts.
pub fn Fn(Dir:&Path, Configure:&str) -> (String, String) {

	let (Realm, Execution) = crate::Support::Repo::Sources::Fn();

	crate::Support::Repo::Write::Fn(
		Dir,

		"lib/internal/bootstrap/realm.js",

		&Realm,
	);

	crate::Support::Repo::Write::Fn(
		Dir,

		"lib/internal/process/pre_execution.js",

		&Execution,
	);

	crate::Support::Repo::Write::Fn(Dir, "configure", Configure);

	#[cfg(unix)]
	{
		let ConfigurePath = Dir.join("configure");

		let mut Permissions =
			std::fs::metadata(&ConfigurePath).expect("metadata").permissions();

		Permissions.set_mode(0o755);

		std::fs::set_permissions(&ConfigurePath, Permissions)
			.expect("chmod configure");

		use std::os::unix::fs::PermissionsExt;
	}

	crate::Support::Repo::Commit::Fn(
		Dir,

		&[
			("configure", Configure),

			("lib/internal/bootstrap/realm.js", &Realm),

			("lib/internal/process/pre_execution.js", &Execution),
		],
	);

	(Realm, Execution)
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
