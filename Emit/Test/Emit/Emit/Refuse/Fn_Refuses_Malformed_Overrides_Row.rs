//! # Emit::Test::Emit::Refuse::Fn_Refuses_Malformed_Overrides_Row: Checks that a non-string override field is refused as `Override_Invalid`
//!
//! ## Contract
//!
//! - Leaf `Emit::Refuse::Fn_Refuses_Malformed_Overrides_Row` of `Emit::Test`;
//!   the parent router contract applies.

/// Checks that a non-string override field is refused as `Override_Invalid`.
#[test]
fn Fn() {

	let Surface = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[crate::Support::Fixture::Row::Fn(Surface, "exact")],

		Some(&[Surface]),
	);

	crate::Support::Override::Write_Overrides::Fn(
		&WaterDir,

		"pub const OVERRIDES:&[Row] = &[Row { Surface: 42 }];",
	);

	let Error = Emit::Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(Error.contains("Override_Invalid:"), "unexpected error: {Error}");

	assert!(!crate::Support::Override::Generated::Fn(&Mountain).exists());

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
