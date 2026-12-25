//! # Emit::Test::SurfaceTree::Write_Element_Retains_Alias_Rows_By_Exact_Product_Id: Proves `SurfaceTree::Write_Element::Fn` retains a dictionary alias row by its exact product `id` even when only the canonica
//!
//! ## Contract
//!
//! - Leaf `SurfaceTree::Write_Element_Retains_Alias_Rows_By_Exact_Product_Id`
//!   of `Emit::Test`; the parent router contract applies.

/// Proves `SurfaceTree::Write_Element::Fn` retains a dictionary alias row by
/// its exact product `id` even when only the canonical `surface` is not a
/// `ProductTile`, while dropping rows that are not product-relevant.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Element = Root.path().join("Element/Wind");

	std::fs::create_dir_all(Element.join("Configuration"))
		.expect("create element");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(&WaterDir).expect("create water");

	let AliasID = "VSCodeAPI/languages/registerHoverProvider";

	let Canonical = "registerHoverProvider";

	let Dropped = "VSCodeAPI/dropped";

	std::fs::write(
		WaterDir.join("SurfaceTable.json"),

		format!(
			r#"{{"surfaces":[
				{{"declared":true,"id":"{AliasID}","kind":"callable","name":"registerHoverProvider","namespace":"VSCodeAPI/languages","observed":true,"surface":"{Canonical}"}},
				{{"declared":true,"id":"{Dropped}","kind":"callable","name":"dropped","namespace":"VSCodeAPI","observed":true,"surface":"{Dropped}"}}
			]}}"#
		),
	)
	.expect("write surface table");

	crate::Support::Fixture::Write_RouteState::Fn(
		&WaterDir,
		&[AliasID.to_string()],
	);

	assert!(
		::Emit::SurfaceTree::Write_Element::Fn(&Element, &WaterDir, "Wind")
			.expect("write element surface tree")
			>= 1
	);

	let Table = std::fs::read_to_string(
		Element.join("Configuration/Generated/SurfaceTable.ts"),
	)
	.expect("read SurfaceTable.ts");

	assert!(Table.contains(AliasID), "alias id must be retained: {Table}");

	assert!(
		Table.contains(Canonical),
		"canonical surface must be rendered: {Table}"
	);

	assert!(
		!Table.contains(Dropped),
		"non-product row must be dropped: {Table}"
	);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
