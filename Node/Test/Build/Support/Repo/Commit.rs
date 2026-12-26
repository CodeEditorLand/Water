//! # Node::Test::Build::Support::Repo::Commit: Commit

//! ## Contract
//!
//! - Leaf `Support::Repo::Commit` of `Node::Test::Build`; the parent router
//!   contract applies.

/// Initialises a git repository at `Dir` and commits `Files` as `fixture`.
pub fn Fn(Dir:&Path, Files:&[(&str, &str)]) {

	let Repo = git2::Repository::init(Dir).expect("init repo");

	{
		let mut Index = Repo.index().expect("index");

		for (Rel, _) in Files {
			Index.add_path(Path::new(Rel)).expect("add path");
		}

		Index.write().expect("write index");

		let Tree = Repo
			.find_tree(Index.write_tree().expect("write tree"))
			.expect("find tree");

		let Sig =
			git2::Signature::now("Water", "water@editor.land").expect("sig");

		Repo.commit(Some("HEAD"), &Sig, &Sig, "fixture", &Tree, &[])
			.expect("commit");
	}
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
