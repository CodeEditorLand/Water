//! # Node::Test::Build::Patch::Patch_Declares_Surveyor_Realm_And_Probe_Entry: Patch_Declares_Surveyor_Realm_And_Probe_Entry
//!
//! ## Contract
//!
//! - Leaf `Patch::Patch_Declares_Surveyor_Realm_And_Probe_Entry` of
//!   `Node::Test::Build`; the parent router contract applies.

/// Proves the patch text declares the `surveyor` builtin, the probe load, the
/// realm policy entry and both file hunks.
#[test]
fn Fn() {

	let Text = std::fs::read_to_string(crate::Support::Files::Patch::Fn())
		.expect("read patch");

	assert!(Text.contains("surveyor"), "patch lacks surveyor builtin");

	assert!(
		Text.contains("WATER_PROBE_PATH"),

		"patch lacks WATER_PROBE_PATH gate"
	);

	assert!(
		Text.contains("process.dlopen"),

		"patch lacks process.dlopen probe load"
	);

	assert!(
		Text.contains("['surveyor', true, null]"),

		"patch lacks realm policy entry"
	);

	assert!(
		Text.contains("lib/internal/bootstrap/realm.js"),

		"patch lacks realm.js hunk"
	);

	assert!(
		Text.contains("lib/internal/process/pre_execution.js"),

		"patch lacks pre_execution.js hunk"
	);

	assert!(Text.contains("lib/surveyor.js"), "patch lacks surveyor.js");

	assert!(Text.contains("setupSurveyor"), "patch lacks setupSurveyor");
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
