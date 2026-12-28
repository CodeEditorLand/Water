//! # Emit::Test::Emit::Refuse::Fn_Refuses_Non_Schema_Surface_Before_Writing: Checks that a non-schema candidate is refused before any write
//!
//! ## Contract
//!
//! - Leaf `Emit::Refuse::Fn_Refuses_Non_Schema_Surface_Before_Writing` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks that a non-schema candidate is refused before any write.
#[test]
fn Fn() {

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[crate::Support::Fixture::Row::Fn("InventedSurface", "exact")],

		Some(&["VSCodeAPI/languages/registerHoverProvider"]),
	);

	let Error = Emit::Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(
		Error.contains("Non_Schema_Surface:InventedSurface"),

		"unexpected error: {Error}"
	);

	assert!(
		!crate::Support::Override::Generated::Fn(&Mountain).exists(),

		"nothing must be written when the gate refuses"
	);

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
