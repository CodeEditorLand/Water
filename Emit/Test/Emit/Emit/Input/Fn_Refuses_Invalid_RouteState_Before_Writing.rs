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

	// Every row, not only ProductTile rows, must carry the ledger fields with
	// their declared types; missing or wrong-typed fields are refused instead
	// of being coerced to false or an empty string.
	std::fs::write(
		WaterDir.join("RouteState.json"),

		serde_json::to_string_pretty(&serde_json::json!({
			"counts": { "ProductTile": 0, "total": 1 },
			"schema": "RouteState/0.0.1",
			"states": { "ProductTile": [] },
			"surfaces": [{
				"Corroborated": false,
				"Gate": false,
				"Product": false,
				"State": "DriverCandidate",
				"Surface": Surface,
			}],
		}))
		.expect("forged missing From"),
	)
	.expect("write forged ledger without From");

	let Error = Emit::Emit::Fn(&Mountain, &WaterDir)
		.expect_err("must refuse a row without From");

	assert!(
		Error.contains("RouteState_Invalid:From"),

		"unexpected error: {Error}"
	);

	assert!(!crate::Support::Override::Generated::Fn(&Mountain).exists());

	std::fs::write(
		WaterDir.join("RouteState.json"),

		serde_json::to_string_pretty(&serde_json::json!({
			"counts": { "ProductTile": 0, "total": 1 },
			"schema": "RouteState/0.0.1",
			"states": { "ProductTile": [] },
			"surfaces": [{
				"Corroborated": false,
				"From": "DriverCandidate",
				"Gate": "no",
				"Product": false,
				"State": "DriverCandidate",
				"Surface": Surface,
			}],
		}))
		.expect("forged wrong-typed Gate"),
	)
	.expect("write forged ledger with string Gate");

	let Error = Emit::Emit::Fn(&Mountain, &WaterDir)
		.expect_err("must refuse a non-boolean Gate");

	assert!(
		Error.contains("RouteState_Invalid:Gate:"),

		"unexpected error: {Error}"
	);

	assert!(!crate::Support::Override::Generated::Fn(&Mountain).exists());

	std::fs::write(
		WaterDir.join("RouteState.json"),

		serde_json::to_string_pretty(&serde_json::json!({
			"counts": { "ProductTile": 0, "total": 1 },
			"schema": "RouteState/0.0.1",
			"states": { "ProductTile": [] },
			"surfaces": [{
				"Corroborated": false,
				"From": "DriverCandidate",
				"Gate": false,
				"Product": "no",
				"State": "DriverCandidate",
				"Surface": Surface,
			}],
		}))
		.expect("forged wrong-typed Product"),
	)
	.expect("write forged ledger with string Product");

	let Error = Emit::Emit::Fn(&Mountain, &WaterDir)
		.expect_err("must refuse a non-boolean Product");

	assert!(
		Error.contains("RouteState_Invalid:Product:"),

		"unexpected error: {Error}"
	);

	assert!(!crate::Support::Override::Generated::Fn(&Mountain).exists());

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
