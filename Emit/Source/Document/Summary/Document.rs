//! # Emit::Summary::Document: route summary manifest value
//!
//! ## Contract
//!
//! - `Fn(Selection, Artifacts) -> Value`: renders the generator-emitted
//!   `Summary.json` manifest from the R2P2 route selection: the route counts
//!   `total`, `routes`, `combinations`, `combinationsValid`,
//!   `combinationsInvalid`, `profiles`, `overlays`, `valid`, `invalid` and
//!   `gate`, plus the reverse artifact list the caller derived from the reverse
//!   pass.
//!
//! ## Limits
//!
//! - Pure JSON builder; it does not read the ledger or `Routes.json`.

/// Renders the route summary manifest for `Selection`.
pub fn Fn(
	Selection:&crate::Route::Selection::Struct,

	Artifacts:&[String],
) -> Value {

	json!({
		"basis": "Water Emit: RouteState route selection and canonical reverse artifact contract",
		"reverse": {
			"artifacts": Artifacts,
			"counts": {
				"artifacts": Artifacts.len(),
			},
		},
		"route": {
			"counts": {
				"combinations": Selection.Combinations,
				"combinationsInvalid": Selection.Combinations_Invalid,
				"combinationsValid": Selection.Combinations_Valid,
				"gate": Selection.Gate,
				"invalid": Selection.Invalid,
				"overlays": Selection.Overlays,
				"profiles": Selection.Profiles,
				"routes": Selection.Routes,
				"total": Selection.Total,
				"valid": Selection.Valid,
			},
		},
		"schema": "WaterSummary/0.0.1",
	})
}

use serde_json::{Value, json};
