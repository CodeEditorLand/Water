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

/// Reads `<WaterDir>/Schema.json` into the typed schema model.
///
/// # Errors
///
/// Returns a path-prefixed error when `Schema.json` is missing, unreadable or
/// malformed.
pub fn Fn(WaterDir:&Path) -> Result<Model, String> {

	let Path = WaterDir.join("Schema.json");

	serde_json::from_value::<Model>(
		Hosted::JSON::Read::Fn(&Path)
			.map_err(|Error| format!("{}: {}", Path.display(), Error))?,
	)
	.map_err(|Error| format!("{}: {}", Path.display(), Error))
}

use std::path::Path;

use Schema::Schema::Shape::Model::Struct as Model;
