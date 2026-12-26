//! # Node::Test::Build::Native::Native_Patch_Declares_Libuv_Hooks_And_Separated_Sections: Native_Patch_Declares_Libuv_Hooks_And_Separated_Sections
//!
//! ## Contract
//!
//! - Leaf `Native::Native_Patch_Declares_Libuv_Hooks_And_Separated_Sections` of
//!   `Node::Test::Build`; the parent router contract applies.

/// Proves `Patch/Native.patch` declares the `water_hook.h` header and the five
/// libuv call sites, and that every diff section starts on its own line.
#[test]
fn Fn() {

	let Text =
		std::fs::read_to_string(crate::Support::Files::Native_Patch::Fn())
			.expect("read native patch");

	assert!(
		Text.contains("+++ b/src/water_hook.h"),

		"native patch lacks water_hook.h header"
	);

	assert!(
		Text.contains("namespace water_hook"),

		"native patch lacks water_hook namespace"
	);

	assert!(
		Text.contains("dlsym(RTLD_DEFAULT, \"WaterNativeRecord\")"),

		"native patch lacks WaterNativeRecord lookup"
	);

	for Marker in [
		"Libuv/fs/open",

		"Libuv/process_wrap/spawn",

		"Libuv/spawn_sync/spawn",

		"Libuv/pipe_wrap/open",

		"Libuv/tcp_wrap/connect",
	] {
		assert!(Text.contains(Marker), "native patch lacks {Marker}");
	}

	for Source in [
		"src/node_file.cc",

		"src/process_wrap.cc",

		"src/spawn_sync.cc",

		"src/pipe_wrap.cc",

		"src/tcp_wrap.cc",
	] {
		assert!(
			Text.contains(&format!("+++ b/{Source}")),

			"native patch lacks {Source} section"
		);
	}

	assert_eq!(
		Text.lines().filter(|Line| Line.starts_with("diff --git ")).count(),

		6,

		"native patch must have six diff sections (header + five call sites)"
	);

	for Line in Text.lines() {
		assert!(
			!(Line.contains("diff --git ") && !Line.starts_with("diff --git ")),

			"diff header is not newline separated: {Line}"
		);
	}

	assert!(Text.ends_with('\n'), "native patch must end with a newline");
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
