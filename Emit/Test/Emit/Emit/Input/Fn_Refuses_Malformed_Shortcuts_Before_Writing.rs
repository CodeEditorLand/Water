//! # Emit::Test::Emit::Input::Fn_Refuses_Malformed_Shortcuts_Before_Writing: Checks that malformed `Shortcuts.json` refuses before any write
//!
//! ## Contract
//!
//! - Leaf `Emit::Input::Fn_Refuses_Malformed_Shortcuts_Before_Writing` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks that malformed `Shortcuts.json` refuses before any write.
#[test]
fn Fn() {

	let A = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[crate::Support::Fixture::Row::Fn(A, "exact")],

		Some(&[A]),
	);

	crate::Support::Override::Write_Shortcuts::Fn(&WaterDir, "{ not json");

	assert!(
		!Emit::Emit::Fn(&Mountain, &WaterDir)
			.expect_err("must refuse")
			.is_empty()
	);

	assert!(
		!crate::Support::Override::Generated::Fn(&Mountain).exists(),

		"nothing must be written when shortcuts are malformed"
	);

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
