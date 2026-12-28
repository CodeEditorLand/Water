//! # Emit::Test::Route::Fn_Refuses_Route_Section_Without_Product_Rows: Proves a `routes` section with no product/valid rows is refused before writing
//!
//! ## Contract
//!
//! - Leaf `Route::Fn_Refuses_Route_Section_Without_Product_Rows` of
//!   `Emit::Test`; the parent router contract applies.

/// Proves a `routes` section with no product/valid rows is refused before
/// writing.
#[test]
fn Fn() {

	let Routes = vec![crate::Support::Fixture::Route_Row::Fn(
		"R4",

		"Route",

		"Gate",

		"Classified",

		"gate route only",

		"fixture",
	)];

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&["VSCodeAPI/window/showInformationMessage"],

		Some(&Routes),
	);

	let Error = Emit::Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(
		Error.contains("Emit refused: No_Valid_Route_Rows"),

		"unexpected error: {Error}"
	);

	assert!(
		!crate::Support::Text::Generated::Fn(&Mountain).exists(),

		"nothing must be written without a product route row"
	);

	drop(Root);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Emit::Route;
