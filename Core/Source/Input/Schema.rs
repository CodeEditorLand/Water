//! # Core::Input::Schema: typed Schema.json reader
//!
//! ## Contract
//!
//! - `Fn(<WaterDir>) -> Result<Model, String>`: reads `<WaterDir>/Schema.json`
//!   into the typed schema model.
//! - Refuses a missing, unreadable or malformed `Schema.json` with a
//!   path-prefixed error (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not check `is_file`; the read error names the path either way.

use std::path::Path;

use Schema::Schema::Model;

/// Reads `<WaterDir>/Schema.json` into the typed schema model.
///
/// # Errors
///
/// Returns a path-prefixed error when `Schema.json` is missing, unreadable or
/// malformed.
pub fn Fn(WaterDir:&Path) -> Result<Model, String> {

	let Path = WaterDir.join("Schema.json");

	let Value = Hosted::JSON::Read(&Path)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	serde_json::from_value::<Model>(Value)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))
}
