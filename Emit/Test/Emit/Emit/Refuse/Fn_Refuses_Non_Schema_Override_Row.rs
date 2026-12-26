//! # Emit::Test::Emit::Refuse::Fn_Refuses_Non_Schema_Override_Row: Checks that a non-schema override row is refused before writing
//!
//! ## Contract
//!
//! - Leaf `Emit::Refuse::Fn_Refuses_Non_Schema_Override_Row` of `Emit::Test`;
//!   the parent router contract applies.

/// Checks that a non-schema override row is refused before writing.
#[test]
fn Fn() {

	let Surface = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[crate::Support::Fixture::Row::Fn(Surface, "exact")],

		Some(&[Surface]),
	);

	crate::Support::Override::Write_Overrides::Fn(
		&WaterDir,

		"pub const OVERRIDES:&[Row] = &[Row { Surface: \"BogusSurface\" }];",
	);

	let Error = Emit::Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(
		Error.contains("Non_Schema_Surface:BogusSurface"),

		"unexpected error: {Error}"
	);

	assert!(
		!crate::Support::Override::Generated::Fn(&Mountain).exists(),

		"nothing must be written when an override row is refused"
	);

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
