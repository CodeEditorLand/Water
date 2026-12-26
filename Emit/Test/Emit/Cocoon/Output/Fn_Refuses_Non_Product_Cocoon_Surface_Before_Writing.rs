//! # Emit::Test::Cocoon::Output::Fn_Refuses_Non_Product_Cocoon_Surface_Before_Writing: Checks `Emit::Fn` refuses a non-product Cocoon protocol surface before writing Mountain or Cocoon trees
//!
//! ## Contract
//!
//! - Leaf `Cocoon::Output::Fn_Refuses_Non_Product_Cocoon_Surface_Before_Writing` of `Emit::Test`; the parent router contract applies.

/// Checks `Emit::Fn` refuses a non-product Cocoon protocol surface before
/// writing Mountain or Cocoon trees.
#[test]
fn Fn() {

	let Surface = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[crate::Support::Fixture::Row::Fn(Surface, "exact")],

		Some(&[Surface]),
	);

	let Cocoon = Root.path().join("Element/Cocoon");

	std::fs::create_dir_all(&Cocoon).expect("create Cocoon");

	crate::Support::Cocoon::Write_Cocoon_Fixture::Fn(&WaterDir);

	crate::Support::Fixture::Write_RouteState_Rows::Fn(
		&WaterDir,

		&[
			(Surface, "ProductTile"),

			("ExtHostRPC/MainThreadCommandsShape", "ProductTile"),

			("ExtHostRPC/MainThreadLanguageModelToolsShape", "ProductTile"),

			("ExtHostRPC/MainThreadThemingShape", "Observed"),
		],
	);

	let Error = Emit::Emit::Fn(&Mountain, &WaterDir)
		.expect_err("must refuse non-product Cocoon surface");

	assert!(
		Error.contains("Emit refused: Non_Product_Surface:"),

		"unexpected error: {Error}"
	);

	assert!(
		Error.contains("ExtHostRPC/MainThreadThemingShape"),

		"unexpected error: {Error}"
	);

	assert!(
		!crate::Support::Override::Generated::Fn(&Mountain)
			.join("Surfaces.rs")
			.exists(),

		"Mountain must not be written before the Cocoon gate passes"
	);

	assert!(
		!Cocoon.join("Configuration/Generated/MainContext.ts").exists(),

		"Cocoon must not be written when the gate refuses"
	);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
