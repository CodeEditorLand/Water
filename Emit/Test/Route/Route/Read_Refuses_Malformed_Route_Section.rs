//! # Emit::Test::Route::Read_Refuses_Malformed_Route_Section: Proves malformed route rows and a non-array `routes` section are refused by `Route::Read::Fn`
//!
//! ## Contract
//!
//! - Leaf `Route::Read_Refuses_Malformed_Route_Section` of `Emit::Test`; the
//!   parent router contract applies.

/// Proves malformed route rows and a non-array `routes` section are refused
/// by `Route::Read::Fn`.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path();

	let Base = json!({
		"schema": "RouteState/0.0.1",
		"states": { "ProductTile": [] },
		"surfaces": [],
	});

	let Cases:Vec<(Value, &str)> = vec![
		(
			json!({
				"schema": "RouteState/0.0.1",
				"states": { "ProductTile": [] },
				"surfaces": [],
				"routes": "not-an-array",
			}),

			"RouteState_Invalid:routes",
		),

		(
			json!({
				"schema": "RouteState/0.0.1",
				"states": { "ProductTile": [] },
				"surfaces": [],
				"routes": [{
					"ID": "R1",
					"Kind": "Route",
					"Status": "Valid",
					"State": "ProductTile",
					"Evidence": "fixture",
				}],
			}),

			"RouteState_Invalid:route:0:Reason",
		),

		(
			json!({
				"schema": "RouteState/0.0.1",
				"states": { "ProductTile": [] },
				"surfaces": [],
				"routes": [{
					"ID": "R1",
					"Kind": "Unknown",
					"Status": "Valid",
					"State": "ProductTile",
					"Reason": "fixture",
					"Evidence": "fixture",
				}],
			}),

			"RouteState_Invalid:route_kind:R1:Unknown",
		),
	];

	for (Document, Expected) in Cases {
		std::fs::write(
			Dir.join("RouteState.json"),

			serde_json::to_string_pretty(&Document).expect("json"),
		)
		.expect("write ledger");

		let Error = match Route::Read::Fn(Dir) {
			Err(Error) => Error,

			Ok(_) => panic!("must refuse"),
		};

		assert!(Error.contains(Expected), "expected {Expected} in {Error}");
	}

	std::fs::write(
		Dir.join("RouteState.json"),

		serde_json::to_string_pretty(&Base).expect("json"),
	)
	.expect("write base ledger");

	let Selection = Route::Read::Fn(Dir).expect("empty routes");

	assert!(Selection.Rows.is_empty());

	assert_eq!(Selection.Total, 0);

	drop(Root);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Emit::Route;
