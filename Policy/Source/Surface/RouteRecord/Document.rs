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

use crate::Surface::RouteRecord::{
	Combination::{
		Compile_For::Fn as Compile_For,
		Preset::Fn as Preset,
		Validate_Combination::Fn as Validate_Combination,
	},
	Constants::{
		Extension_Hosts::Const as EXTENSION_HOSTS,
		Invariants::Const as INVARIANTS,
		Overlays::Const as OVERLAYS,
		Presets::Const as PRESETS,
		Profiles::Const as PROFILES,
		Shells::Const as SHELLS,
		Transports::Const as TRANSPORTS,
		Workbenches::Const as WORKBENCHES,
	},
	Invariants::Fn as Invariants,
	Named_Rows::Fn as Named_Rows,
	Policy_Row::Struct as Policy_Row,
	Policy_Rows::Fn as Policy_Rows,
	Row::Struct as Row,
	Rows::Fn as Rows,
};
