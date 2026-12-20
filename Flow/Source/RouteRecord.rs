//! # Flow::RouteRecord: deterministic build-organization Routes.json ledger
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path) -> Result<Value, String>`: resolves the target
//!   directory through `Hosted::File::Resolve_Marked` (`WaterDir` when it holds
//!   `Coverage.json` / `RouteState.json` / `Routes.json` / `Policy.json`,
//!   otherwise `WaterDir/Target`), builds the deterministic route/variant
//!   document from `Policy::RouteRecord::Document()` (all `R1`-`R43` named
//!   routes, all `840` four-dimension combinations with `84` valid and `756`
//!   invalid invariant refusals, all `35` profiles and all `13` overlays) and
//!   writes `<Target>/Routes.json`.
//! - `MUST` preserve every configuration: no route, combination, profile or
//!   overlay is dropped; invalid combinations carry the exact `Invalid_Route:
//!   <Field>=<value>: <reason>` invariant refusal and unimplemented/legacy
//!   routes carry `Gate` with evidence.
//! - `MUST` sort rows by `ID` and write deterministic bytes; repeated calls and
//!   distinct directories produce identical content.
//! - Refuses an unwritable target through `Hosted::JSON::Write` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - The route spec is the explicit table owned by `Policy::RouteRecord`; this
//!   module owns target resolution and the `Routes.json` write only.
//! - Does not read `Mountain/Configuration/Source/Route.rs` or the notes at
//!   runtime; tests pin the explicit tables against them.

use std::path::{Path, PathBuf};

use serde_json::Value;

/// Resolves the directory holding the Water ledgers through the shared
/// Substrate marker resolver.
fn Target_Dir(WaterDir:&Path) -> PathBuf {

	Hosted::File::Resolve_Marked(
		WaterDir,

		"Target",

		&["Coverage.json", "RouteState.json", "Routes.json", "Policy.json"],
	)
}

/// Writes deterministic `Routes.json` to the resolved target directory and
/// returns the written document.
///
/// # Errors
///
/// Returns the write refusal from `Hosted::JSON::Write` naming the path.
pub fn Fn(WaterDir:&Path) -> Result<Value, String> {

	let Target = Target_Dir(WaterDir);

	let Document = Policy::RouteRecord::Document();

	let Path = Target.join("Routes.json");

	Hosted::JSON::Write(&Path, &Document)?;

	Ok(Document)
}

/// Returns the canonical route/variant rows.
pub fn Rows() -> Vec<Policy::RouteRecord::Row> { Policy::RouteRecord::Rows() }
