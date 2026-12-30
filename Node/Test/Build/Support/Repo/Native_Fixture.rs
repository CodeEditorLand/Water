//! # Node::Test::Build::Support::Repo::Native_Fixture: Native_Fixture

//! ## Contract
//!
//! - Leaf `Support::Repo::Native_Fixture` of `Node::Test::Build`; the parent
//!   router contract applies.

/// Copies the Node C++ sources touched by `Patch/Native.patch` into a scratch
/// repository; returns `false` when the local checkout is absent.
pub fn Fn(Dir:&Path) -> bool {

	let Checkout = crate::Support::Files::Node::Fn();

	let mut Committed:Vec<(&str, String)> = Vec::new();

	for Rel in [
		"src/node_file.cc",

		"src/process_wrap.cc",

		"src/spawn_sync.cc",

		"src/pipe_wrap.cc",

		"src/tcp_wrap.cc",
	] {
		let Source = Checkout.join(Rel);

		if !Source.is_file() {
			return false;
		}

		let Text = std::fs::read_to_string(&Source).expect("read node source");

		crate::Support::Repo::Write::Fn(Dir, Rel, &Text);

		Committed.push((Rel, Text));
	}

	crate::Support::Repo::Commit::Fn(Dir, &{
		let Eliminated:Vec<(&str, &str)> =
			Committed.iter().map(|(Rel, Text)| (*Rel, Text.as_str())).collect();

		Eliminated
	});

	true
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
