//! # Emit::Test::Emit::Refuse::Fn_Refuses_Map_Without_Files_Array: Checks a map without a `files` array is refused before any write
//!
//! ## Contract
//!
//! - Leaf `Emit::Refuse::Fn_Refuses_Map_Without_Files_Array` of `Emit::Test`;
//!   the parent router contract applies.

/// Checks a map without a `files` array is refused as `Map_Invalid` before any
/// generated file is written.
#[test]
fn Fn() {

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[crate::Support::Fixture::Row::Fn(
			"VSCodeAPI/window/showInformationMessage",

			"exact",
		)],

		Some(&["VSCodeAPI/window/showInformationMessage"]),
	);

	std::fs::write(
		WaterDir.join("Map").join("Mountain.json"),

		r#"{"route":"Mountain"}"#,
	)
	.expect("write map without files");

	let Error = Emit::Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(Error.contains("Map_Invalid"), "unexpected error: {Error}");

	assert!(!crate::Support::Override::Generated::Fn(&Mountain).exists());

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
