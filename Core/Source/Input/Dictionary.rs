//! # Core::Input::Dictionary: dictionary.json surface reader
//!
//! ## Contract
//!
//! - `Fn(<WaterDir>) -> Result<BTreeSet<String>, String>`: reads
//!   `<WaterDir>/dictionary.json` `surfaces` into exact deduplicated names via
//!   `Surface::Dictionary_Checked`.
//! - Refuses a missing, unreadable, malformed or empty dictionary
//!   (`Dictionary_Missing` or a path-prefixed parse error; mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Only the `surfaces` array is read; other dictionary keys are ignored.

use std::{collections::BTreeSet, path::Path};

/// Reads `<WaterDir>/dictionary.json` `surfaces` into exact deduplicated names.
///
/// # Errors
///
/// Returns `Dictionary_Missing` when the file is absent, unreadable or has no
/// surfaces, and a path-prefixed error when the JSON is malformed.
pub fn Fn(WaterDir:&Path) -> Result<BTreeSet<String>, String> {
	let Path = WaterDir.join("dictionary.json");

	let Text = crate::File::Read(&Path)
		.map_err(|_| format!("Dictionary_Missing: {}", Path.display()))?;

	let Value = crate::JSON::Parse(&Text)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Out = crate::Surface::Dictionary_Checked(&Value)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	if Out.is_empty() {
		return Err(format!("Dictionary_Missing: {}", Path.display()));
	}

	Ok(Out)
}
