//! # Emit::Test::Route::Fn_Refuses_Invalid_Product_Route_Before_Writing: Proves a `ProductTile` route row whose status is not `Valid` is refused before any write
//!
//! ## Contract
//!
//! - Leaf `Route::Fn_Refuses_Invalid_Product_Route_Before_Writing` of
//!   `Emit::Test`; the parent router contract applies.

/// Proves a `ProductTile` route row whose status is not `Valid` is refused
/// before any write.
#[test]
fn Fn() {

	let Routes = vec![crate::Support::Fixture::Route_Row::Fn(
		"R9",

		"Route",

		"Gate",

		"ProductTile",

		"product route with gate status",

		"fixture",
	)];

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&["VSCodeAPI/window/showInformationMessage"],

		Some(&Routes),
	);

	let Error = Emit::Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(
		Error.contains("RouteState_Invalid:route_product_invalid:R9"),

		"unexpected error: {Error}"
	);

	assert!(
		!crate::Support::Text::Generated::Fn(&Mountain).exists(),

		"nothing must be written when a product route is invalid"
	);

	drop(Root);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Emit::Route;
