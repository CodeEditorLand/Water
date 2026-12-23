//! # Emit::Summary: emitted Water route summary manifest
//!
//! ## Contract
//!
//! - `Reverse_Artifacts(<WaterDir>) -> Vec<String>`: derives the sorted
//!   reverse-pass artifact list relative to `WaterDir` from the reverse pass
//!   output: the `artifacts` array of `<WaterDir>/Reverse.json` when present,
//!   else the sorted `.rs` files under `<WaterDir>/Reverse/Mountain/Generated`.
//!   There is no literal artifact list here.
//! - `Document(<Selection>, <Artifacts>) -> Value`: renders the
//!   generator-emitted `Summary.json` manifest from the R2P2 route selection:
//!   the route counts `total`, `routes`, `combinations`, `combinationsValid`,
//!   `combinationsInvalid`, `profiles`, `overlays`, `valid`, `invalid` and
//!   `gate`, plus the reverse artifact list the caller derived from the reverse
//!   pass.
//! - `Source(<Selection>, <Artifacts>) -> String`: pretty JSON for
//!   `Summary.json`.
//! - `Write(<Dir>, <Selection>, <Artifacts>) -> Result<(), String>`: writes
//!   `<Dir>/Summary.json` through `Emit::Write` (mechanism: `Result`); `Emit`
//!   passes the resolved Water target directory so the manifest stays a
//!   Water-owned ledger.
//! - `MUST` keep the route counts pinned to the canonical `Routes.json`
//!   contract: `1175` total, `43` routes, `1080` combinations (`120` valid,
//!   `960` invalid), `39` profiles, `13` overlays, `176` valid, `961` invalid
//!   and `38` gate.
//! - `MUST` keep the reverse artifact list sorted and identical to the list the
//!   reverse pass returns for the canonical fixture schema; the checked-in
//!   `Emit/Summary.json` pins the 7 canonical paths.
//!
//! ## Limits
//!
//! - Counts are derived from `Route::Selection`; this module does not read the
//!   ledger or `Routes.json` itself.
//! - Emit does not run the reverse pass: `Reverse_Artifacts` reports the
//!   reverse output already present under `WaterDir` (ledger first, then
//!   generated stubs), so a directory with no reverse output reports an empty
//!   list.
//! - The checked-in `Emit/Summary.json` is the canonical emitted snapshot
//!   consumed by the route and reverse tests; `Emit::Fn` writes the same
//!   document shape into the resolved Water target directory with the reverse
//!   output present under `WaterDir`.

use std::path::Path;

use serde_json::{Value, json};

/// Manifest file name written into the resolved Water target directory.
pub const MANIFEST:&str = "Summary.json";

/// Derives the sorted reverse-pass artifact list relative to `WaterDir`.
///
/// The reverse pass owns the artifact paths: `Reverse::Reverse::Fn` writes them
/// to `<WaterDir>/Reverse.json` under `artifacts` and materializes the stubs
/// under `<WaterDir>/Reverse/Mountain/Generated`. This reads that output rather
/// than keeping a second literal copy of the list.
pub fn Reverse_Artifacts(WaterDir:&Path) -> Vec<String> {
	let Ledger = WaterDir.join("Reverse.json");

	if let Some(Text) = Hosted::File::ReadOptional::Fn(&Ledger) {
		if let Ok(Value) = Tabular::JSON::Parse(&Text) {
			if let Some(Items) =
				Value.get("artifacts").and_then(Value::as_array)
			{
				let mut Paths:Vec<String> = Items
					.iter()
					.filter_map(|Item| Item.as_str().map(String::from))
					.collect();

				Paths.sort();

				return Paths;
			}
		}
	}

	let Generated = WaterDir.join("Reverse").join("Mountain").join("Generated");

	if Generated.is_dir() {
		let mut Paths:Vec<String> =
			Hosted::Walk::Files::Fn(&Generated, Some("rs"))
				.into_iter()
				.filter_map(|Item| {
					Item.strip_prefix(WaterDir).ok().map(|Relative| {
						Relative.to_string_lossy().replace('\\', "/")
					})
				})
				.collect();

		Paths.sort();

		return Paths;
	}

	Vec::new()
}

/// Renders the route summary manifest for `Selection`.
pub fn Document(
	Selection:&crate::Route::Selection,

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

/// Renders `Summary.json` as pretty JSON.
pub fn Source(
	Selection:&crate::Route::Selection,

	Artifacts:&[String],
) -> String {
	serde_json::to_string_pretty(&Document(Selection, Artifacts))
		.unwrap_or_default()
}

/// Writes `<Dir>/Summary.json` for `Selection`.
///
/// # Errors
///
/// Returns the write refusal from `Emit::Write` naming the path.
pub fn Write(
	Dir:&Path,

	Selection:&crate::Route::Selection,

	Artifacts:&[String],
) -> Result<(), String> {
	crate::Write::Fn(&Dir.join(MANIFEST), &Source(Selection, Artifacts))
}
