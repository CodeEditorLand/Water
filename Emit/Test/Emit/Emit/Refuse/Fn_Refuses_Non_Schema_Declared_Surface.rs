//! # Emit::Test::Emit::Refuse::Fn_Refuses_Non_Schema_Declared_Surface: Checks that a non-schema map `surface` field is refused before writing
//!
//! ## Contract
//!
//! - Leaf `Emit::Refuse::Fn_Refuses_Non_Schema_Declared_Surface` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks that a non-schema map `surface` field is refused before writing.
#[test]
fn Fn() {

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[crate::Support::Fixture::Row::Fn(
			"VSCodeAPI/languages/registerHoverProvider",

			"exact",
		)],

		Some(&["VSCodeAPI/languages/registerHoverProvider"]),
	);

	let MapPath = WaterDir.join("Map/Mountain.json");

	let Text = std::fs::read_to_string(&MapPath).expect("read map");

	std::fs::write(
		&MapPath,

		Text.replace(
			"\"surface\": \"VSCodeAPI/languages/registerHoverProvider\"",

			"\"surface\": \"BogusSurface\"",
		),
	)
	.expect("write map");

	let Error = Emit::Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(
		Error.contains("Non_Schema_Surface:BogusSurface"),

		"unexpected error: {Error}"
	);

	assert!(!crate::Support::Override::Generated::Fn(&Mountain).exists());

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
