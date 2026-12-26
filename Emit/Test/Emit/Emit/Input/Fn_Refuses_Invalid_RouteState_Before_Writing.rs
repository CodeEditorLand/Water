//! # Emit::Test::Emit::Input::Fn_Refuses_Invalid_RouteState_Before_Writing: Checks the product gate refuses malformed and uncorroborated ledgers
//!
//! ## Contract
//!
//! - Leaf `Emit::Input::Fn_Refuses_Invalid_RouteState_Before_Writing` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks the product gate refuses malformed and uncorroborated ledgers.
#[test]
fn Fn() {

	let Surface = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[crate::Support::Fixture::Row::Fn(Surface, "exact")],

		Some(&[Surface]),
	);

	std::fs::write(
		WaterDir.join("RouteState.json"),

		serde_json::to_string_pretty(&serde_json::json!({
			"counts": { "ProductTile": 1, "total": 1 },
			"schema": "RouteState/0.0.1",
			"states": { "ProductTile": [Surface] },
			"surfaces": [{
				"Corroborated": true,
				"From": "Corroborated",
				"Gate": false,
				"Product": true,
				"State": "ProductTile",
				"Surface": Surface,
			}],
		}))
		.expect("forged json"),
	)
	.expect("write forged route state");

	let Error = Emit::Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(
		Error.contains(
			"RouteState_Invalid:product_tile_requires_corroboration_and_gate:"
		),

		"unexpected error: {Error}"
	);

	assert!(!crate::Support::Override::Generated::Fn(&Mountain).exists());

	std::fs::write(WaterDir.join("RouteState.json"), "{ not json")
		.expect("write malformed route state");

	let Error = Emit::Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(Error.contains("RouteState_Invalid:"), "unexpected error: {Error}");

	assert!(!crate::Support::Override::Generated::Fn(&Mountain).exists());

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
