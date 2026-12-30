//! # Flow::RouteRecord: deterministic build-organization Routes.json ledger
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path) -> Result<Value, String>`: resolves the target
//!   directory through `Hosted::File::ResolveMarked::Fn` (`WaterDir` when it
//!   holds `Coverage.json` / `RouteState.json` / `Routes.json` / `Policy.json`,
//!   otherwise `WaterDir/Target`), builds the deterministic route/variant
//!   document from `Policy::RouteRecord::Document::Fn()` (all `R1`-`R43` named
//!   routes, all `1080` four-dimension combinations with `120` valid and `960`
//!   invalid invariant refusals, all `39` profiles and all `13` overlays) and
//!   writes `<Target>/Routes.json`.
//! - `MUST` preserve every configuration: no route, combination, profile or
//!   overlay is dropped; invalid combinations carry the exact `Invalid_Route:
//!   <Field>=<value>: <reason>` invariant refusal and unimplemented/legacy
//!   routes carry `Gate` with evidence.
//! - `MUST` sort rows by `ID` and write deterministic bytes; repeated calls and
//!   distinct directories produce identical content.
//! - Refuses a drifted route spec table through
//!   `Policy::RouteRecord::Check::Fn` (`RouteRecord check refused: ...`) before
//!   building the document, and an unwritable target through
//!   `Hosted::JSON::Write` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The route spec is the explicit table owned by `Policy::RouteRecord`; this
//!   module owns target resolution and the `Routes.json` write only.
//! - Does not read `Mountain/Configuration/Source/Route.rs` or the notes at
//!   runtime; tests pin the explicit tables against them.

mod Target_Dir;

pub mod Rows;

/// Writes deterministic `Routes.json` to the resolved target directory and
/// returns the written document.
///
/// # Errors
///
/// Returns the write refusal from `Hosted::JSON::Write` naming the path.
pub fn Fn(WaterDir:&Path) -> Result<Value, String> {

	let Target = Target_Dir::Fn(WaterDir);

	Policy::RouteRecord::Check::Fn()?;

	let Document = Policy::RouteRecord::Document::Fn();

	Hosted::JSON::Write::Fn(&Target.join("Routes.json"), &Document)?;

	Ok(Document)
}

use std::path::Path;

use serde_json::Value;
