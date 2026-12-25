//! # Emit::Test::Support::Fixture::Write_RouteState_Rows: Writes a valid R2P2 `RouteState.json` from `(Surface, State)` rows; only `ProductTile` rows carry `Product`, `Corroborat
//!
//! ## Contract
//!
//! - Leaf `Support::Fixture::Write_RouteState_Rows` of `Emit::Test`; the parent
//!   router contract applies.

/// Writes a valid R2P2 `RouteState.json` from `(Surface, State)` rows; only
/// `ProductTile` rows carry `Product`, `Corroborated` and `Gate` true.
pub(crate) fn Fn(WaterDir:&Path, Rows:&[(&str, &str)]) {
	let mut Sorted = Rows.to_vec();

	Sorted.sort_by(|Left, Right| Left.0.cmp(Right.0));

	let Surfaces:Vec<serde_json::Value> = Sorted
		.iter()
		.map(|(Surface, State)| {
			let Product = *State == "ProductTile";

			let Corroboration = if Product {
				serde_json::json!({
					"Agree": true,
					"Independent": true,
					"Sources": ["Harness/Events.json", "Policy.json"],
					"Witness": "fixture witness",
				})
			} else {
				serde_json::Value::Null
			};

			serde_json::json!({
				"Classification": "Observed",
				"Corroborated": Product,
				"Corroboration": Corroboration,
				"From": if Product { "Corroborated" } else { "DriverCandidate" },
				"Gate": Product,
				"Product": Product,
				"State": State,
				"Surface": Surface,
				"Witness": serde_json::Value::Null,
			})
		})
		.collect();

	let mut Product:Vec<String> = Sorted
		.iter()
		.filter(|(_, State)| *State == "ProductTile")
		.map(|(Surface, _)| (*Surface).to_string())
		.collect();

	Product.sort();

	Product.dedup();

	std::fs::write(
		WaterDir.join("RouteState.json"),
		serde_json::to_string_pretty(&serde_json::json!({
			"counts": {
				"Classified": 0,
				"Corroborated": 0,
				"DriverCandidate": 0,
				"Gap": 0,
				"Observed": 0,
				"ProductTile": Product.len(),
				"total": Surfaces.len(),
			},
			"demotions": [],
			"promotions": [],
			"schema": "RouteState/0.0.1",
			"states": {
				"Classified": [],
				"Corroborated": [],
				"DriverCandidate": [],
				"Gap": [],
				"Observed": [],
				"ProductTile": Product,
			},
			"surfaces": Surfaces,
		}))
		.expect("route state json"),
	)
	.expect("write route state");
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
