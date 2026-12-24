//! # Policy::Surface::RouteRecord::Document: Document
//!
//! ## Contract
//!
//! - `Document() -> Value` renders `Routes.json` with `schema`, `basis`,
//!   `dimensions`, `invariants`, `counts`, `rows` and the `routes` alias.

pub fn Fn() -> Value {
	let Rows = Rows();

	let Route_Count = Rows.iter().filter(|Row| Row.Kind == "Route").count();

	let Combination_Count =
		Rows.iter().filter(|Row| Row.Kind == "Combination").count();

	let Profile_Count = Rows.iter().filter(|Row| Row.Kind == "Profile").count();

	let Overlay_Count = Rows.iter().filter(|Row| Row.Kind == "Overlay").count();

	let Valid_Count = Rows.iter().filter(|Row| Row.Status == "Valid").count();

	let Invalid_Count =
		Rows.iter().filter(|Row| Row.Status == "Invalid").count();

	let Gate_Count = Rows.iter().filter(|Row| Row.Status == "Gate").count();

	let Combination_Valid = Rows
		.iter()
		.filter(|Row| Row.Kind == "Combination" && Row.Status == "Valid")
		.count();

	let Combination_Invalid = Rows
		.iter()
		.filter(|Row| Row.Kind == "Combination" && Row.Status == "Invalid")
		.count();

	let Rows_Value = serde_json::to_value(&Rows).unwrap_or_else(|_| json!([]));

	json!({
		"basis": "Route-Matrix-2026-12-18.md + Variants-2026-12-18.md + Mountain Route.rs (explicit spec table)",
		"counts": {
			"combinations": Combination_Count,
			"combinationsInvalid": Combination_Invalid,
			"combinationsValid": Combination_Valid,
			"gate": Gate_Count,
			"invalid": Invalid_Count,
			"overlays": Overlay_Count,
			"profiles": Profile_Count,
			"routes": Route_Count,
			"total": Rows.len(),
			"valid": Valid_Count,
		},
		"dimensions": {
			"ExtensionHost": EXTENSION_HOSTS,
			"Shell": SHELLS,
			"Transport": TRANSPORTS,
			"Workbench": WORKBENCHES,
			"finer": {
				"ExtensionHost": ["CocoonInProcess", "WebWorker", "WASM"],
				"Transport": ["MessagePort"],
				"Workbench": ["Embedded", "RemoteWeb"],
			},
		},
		"invariants": INVARIANTS,
		"routes": Rows_Value,
		"rows": Rows_Value.clone(),
		"schema": "Routes/0.0.1",
	})
}

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use crate::Surface::RouteRecord::Constants::Shells::Const as SHELLS;
use crate::Surface::RouteRecord::Constants::Workbenches::Const as WORKBENCHES;
use crate::Surface::RouteRecord::Constants::Extension_Hosts::Const as EXTENSION_HOSTS;
use crate::Surface::RouteRecord::Constants::Transports::Const as TRANSPORTS;
use crate::Surface::RouteRecord::Constants::Invariants::Const as INVARIANTS;
use crate::Surface::RouteRecord::Constants::Presets::Const as PRESETS;
use crate::Surface::RouteRecord::Constants::Profiles::Const as PROFILES;
use crate::Surface::RouteRecord::Constants::Overlays::Const as OVERLAYS;
use crate::Surface::RouteRecord::Row::Struct as Row;
use crate::Surface::RouteRecord::Policy_Row::Struct as Policy_Row;
use crate::Surface::RouteRecord::Invariants::Fn as Invariants;
use crate::Surface::RouteRecord::Combination::Preset::Fn as Preset;
use crate::Surface::RouteRecord::Combination::Compile_For::Fn as Compile_For;
use crate::Surface::RouteRecord::Combination::Validate_Combination::Fn as Validate_Combination;
use crate::Surface::RouteRecord::Named_Rows::Fn as Named_Rows;
use crate::Surface::RouteRecord::Rows::Fn as Rows;
use crate::Surface::RouteRecord::Policy_Rows::Fn as Policy_Rows;
