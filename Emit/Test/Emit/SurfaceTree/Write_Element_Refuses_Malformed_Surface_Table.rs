//! # Emit::Test::SurfaceTree::Write_Element_Refuses_Malformed_Surface_Table: Checks `SurfaceTree::Write_Element::Fn` refuses a malformed shared surface table
//!
//! ## Contract
//!
//! - Leaf `SurfaceTree::Write_Element_Refuses_Malformed_Surface_Table` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks `SurfaceTree::Write_Element::Fn` refuses a malformed shared surface
/// table.
#[test]
fn Fn() {
	let Surface = "VSCodeAPI/languages/registerHoverProvider";

	let (Root, _Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[crate::Support::Fixture::Row::Fn(Surface, "exact")],
		Some(&[Surface]),
	);

	let Wind = Root.path().join("Element/Wind");

	std::fs::create_dir_all(Wind.join("Configuration/Source"))
		.expect("create Wind");

	std::fs::write(
		WaterDir.join("SurfaceTable.json"),

		r#"{"surfaces":[{"id":"x","surface":"x","kind":"weird","namespace":"n","name":"x","declared":true,"observed":true}]}"#,
	)
	.expect("write surface table");

	let Error =
		::Emit::SurfaceTree::Write_Element::Fn(&Wind, &WaterDir, "Wind")
			.expect_err("must refuse");

	assert!(
		Error.contains("SurfaceTable_Invalid:kind:weird"),
		"unexpected error: {Error}"
	);

	assert!(
		!Wind.join("Configuration/Generated/SurfaceTable.ts").exists(),
		"must not emit a malformed table"
	);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
