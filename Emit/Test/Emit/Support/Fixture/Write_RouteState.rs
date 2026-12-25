//! # Emit::Test::Support::Fixture::Write_RouteState: Writes a minimal valid R2P2 `RouteState.json` whose listed surfaces are all corroborated `ProductTile` rows; other state
//!
//! ## Contract
//!
//! - Leaf `Support::Fixture::Write_RouteState` of `Emit::Test`; the parent
//!   router contract applies.

/// Writes a minimal valid R2P2 `RouteState.json` whose listed surfaces are all
/// corroborated `ProductTile` rows; other states are empty.
pub(crate) fn Fn(WaterDir:&Path, Product:&[String]) {
	let mut Names = Product.to_vec();

	Names.sort();

	Names.dedup();

	let Count = Names.len();

	let Rows:Vec<serde_json::Value> = Names
		.iter()
		.map(|Surface| {
			serde_json::json!({
				"Classification": "Observed",
				"Corroborated": true,
				"Corroboration": {
					"Agree": true,
					"Independent": true,
					"Sources": ["Harness/Events.json", "Policy.json"],
					"Witness": "fixture witness",
				},
				"From": "Corroborated",
				"Gate": true,
				"Product": true,
				"State": "ProductTile",
				"Surface": Surface,
				"Witness": serde_json::Value::Null,
			})
		})
		.collect();

	std::fs::write(
		WaterDir.join("RouteState.json"),
		serde_json::to_string_pretty(&serde_json::json!({
			"counts": {
				"Classified": 0,
				"Corroborated": 0,
				"DriverCandidate": 0,
				"Gap": 0,
				"Observed": 0,
				"ProductTile": Count,
				"total": Count,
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
				"ProductTile": Names,
			},
			"surfaces": Rows,
		}))
		.expect("route state json"),
	)
	.expect("write route state");
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
