//! # Emit::Test::Support::Fixture::Write_RouteState: Writes a valid R2P2 `RouteState.json` whose listed surfaces are all corroborated `ProductTile` rows, optionally with a `
//!
//! ## Contract
//!
//! - Leaf `Support::Fixture::Write_RouteState` of `Emit::Test`; the parent
//!   router contract applies.

/// Writes a valid R2P2 `RouteState.json` whose listed surfaces are all
/// corroborated `ProductTile` rows, optionally with a `routes` section.
pub(crate) fn Fn(WaterDir:&Path, Surfaces:&[&str], Routes:Option<&[Value]>) {
	let mut Names:Vec<String> =
		Surfaces.iter().map(|Item| (*Item).to_string()).collect();

	Names.sort();

	Names.dedup();

	let Count = Names.len();

	let Surface_Rows:Vec<Value> = Names
		.iter()
		.map(|Surface| {
			json!({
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
				"Witness": Value::Null,
			})
		})
		.collect();

	let mut Document = json!({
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
		"surfaces": Surface_Rows,
	});

	if let Some(Routes) = Routes {
		Document["routes"] = json!(Routes);
	}

	std::fs::write(
		WaterDir.join("RouteState.json"),
		serde_json::to_string_pretty(&Document).expect("route state json"),
	)
	.expect("write route state");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tempfile::TempDir;
use ::Emit::{Emit, Route};
