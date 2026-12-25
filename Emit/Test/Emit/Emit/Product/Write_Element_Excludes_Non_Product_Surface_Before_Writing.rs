//! # Emit::Test::Emit::Product::Write_Element_Excludes_Non_Product_Surface_Before_Writing: Checks a non-product `SurfaceTable.json` row is excluded before writing, so only `ProductTile` rows reach an explicitly
//!
//! ## Contract
//!
//! - Leaf `Emit::Product::Write_Element_Excludes_Non_Product_Surface_Before_Writing` of `Emit::Test`; the parent router contract applies.

/// Checks a non-product `SurfaceTable.json` row is excluded before writing,
/// so only `ProductTile` rows reach an explicitly written Element tree.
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

	std::fs::write(WaterDir.join("SurfaceTable.json"), format!(
		r#"{{"surfaces":[{{"declared":true,"id":"{Surface}","kind":"callable","name":"registerHoverProvider","namespace":"VSCodeAPI/languages","observed":true,"surface":"{Surface}"}},{{"declared":false,"id":"workspace.save","kind":"field","name":"save","namespace":"workspace","observed":true,"surface":"workspace.save"}}]}}"#
	))
		.expect("write surface table");

	crate::Support::Fixture::Write_RouteState::Fn(
		&WaterDir,
		&[Surface.to_string()],
	);

	assert_eq!(
		::Emit::SurfaceTree::Write_Element::Fn(&Wind, &WaterDir, "Wind")
			.expect("emit product rows"),
		3,
		"SurfaceTable, Module and override README"
	);

	let WindSurface = std::fs::read_to_string(
		Wind.join("Configuration/Generated/SurfaceTable.ts"),
	)
	.expect("read Wind surface table");

	assert!(
		WindSurface.contains(Surface),
		"ProductTile Wind row must be emitted: {WindSurface}"
	);

	assert!(
		!WindSurface.contains("workspace.save"),
		"non-product Wind row must be excluded: {WindSurface}"
	);

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
