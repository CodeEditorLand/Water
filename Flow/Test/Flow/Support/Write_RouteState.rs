//! # Flow::Test::Flow::Support::Write_RouteState: Write_RouteState

//! ## Contract
//!
//! - Leaf `Support::Write_RouteState` of `Flow::Test::Flow`; the parent router contract applies.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use ::Flow::{Flow, Selfcheck};

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;

/// Writes a valid R2P2 `RouteState.json` whose listed surfaces are corroborated
/// `ProductTile` rows; other states are empty. This is a fixture ledger for the
/// product-boundary Emit gate, not a promotion shortcut: real ledgers start
/// with zero `ProductTile` rows until promotions land.
pub fn Fn(WaterDir:&Path, Product:&[String]) {
	let mut Names = Product.to_vec();

	Names.sort();

	Names.dedup();

	let Count = Names.len();

	let Rows:Vec<Value> = Names
		.iter()
		.map(|Surface| {
			json!({
				"Classification": "Observed",
				"Corroborated": true,
				"From": "Corroborated",
				"Gate": true,
				"Policy": Value::Null,
				"Product": true,
				"State": "ProductTile",
				"Surface": Surface,
				"Witness": Value::Null,
			})
		})
		.collect();

	JSON::Write::Fn(
		&WaterDir.join("RouteState.json"),
		&json!({
			"basis": "fixture RouteState ledger",
			"classifications": {
				"control": [],
				"gap": [],
				"policySkipped": [],
				"unobservable": [],
			},
			"counts": {
				"Classified": 0,
				"Corroborated": 0,
				"DriverCandidate": 0,
				"Gap": 0,
				"Observed": 0,
				"ProductTile": Count,
				"policyRows": 0,
				"routeControl": 0,
				"routeDeclared": 0,
				"routeGap": 0,
				"routeObserved": 0,
				"routePolicyMissing": 0,
				"routePolicySkipped": 0,
				"routeUnmatched": 0,
				"routeUnobservable": 0,
				"total": Count,
				"unobservableRows": 0,
			},
			"demotions": [],
			"inputs": {
				"Coverage": { "path": "Coverage.json", "present": false },
				"Policy": { "path": "Policy.json", "present": false, "rows": 0 },
				"Unobservable": {
					"path": "Unobservable.json",
					"present": false,
					"rows": 0,
				},
			},
			"policyMissing": [],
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
			"unmatched": [],
			"witnesses": {},
		}),
	)
	.expect("write RouteState.json");
}
