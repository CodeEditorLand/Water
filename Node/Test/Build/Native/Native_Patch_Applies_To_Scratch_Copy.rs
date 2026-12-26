//! # Node::Test::Build::Native::Native_Patch_Applies_To_Scratch_Copy: Native_Patch_Applies_To_Scratch_Copy
//!
//! ## Contract
//!
//! - Leaf `Native::Native_Patch_Applies_To_Scratch_Copy` of
//!   `Node::Test::Build`; the parent router contract applies.

/// Proves `Patch/Native.patch` applies with git2 to a scratch copy of the Node
/// C++ sources and installs every hook call site.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Repo = Root.path().join("node");

	if !crate::Support::Repo::Native_Fixture::Fn(&Repo) {
		return;
	}

	Water::Node::Apply::Fn(&Repo, &crate::Support::Files::Native_Patch::Fn())
		.expect("apply native patch");

	assert!(
		std::fs::read_to_string(Repo.join("src/water_hook.h"))
			.expect("read water_hook.h")
			.contains("WaterNativeRecord"),

		"water_hook.h does not call WaterNativeRecord"
	);

	for (File, Marker) in [
		("src/node_file.cc", "Libuv/fs/open"),

		("src/process_wrap.cc", "Libuv/process_wrap/spawn"),

		("src/spawn_sync.cc", "Libuv/spawn_sync/spawn"),

		("src/pipe_wrap.cc", "Libuv/pipe_wrap/open"),

		("src/tcp_wrap.cc", "Libuv/tcp_wrap/connect"),
	] {
		let Text = std::fs::read_to_string(Repo.join(File))
			.unwrap_or_else(|Error| panic!("read {File}: {Error}"));

		assert!(
			Text.contains("#include \"water_hook.h\""),

			"{File} does not include water_hook.h"
		);

		assert!(Text.contains(Marker), "{File} lacks {Marker}");
	}
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
