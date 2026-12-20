//! # Core::Input::Dictionary: Dictionary.json surface reader
//!
//! ## Contract
//!
//! - `Fn(<WaterDir>) -> Result<BBTreeSet<String>, String>`: reads
//!   `<WaterDir>/Dictionary.json` `surfaces` into exact deduplicated names via
//!   `Surface::Dictionary_Checked`.
//! - Refuses a missing, unreadable, malformed or empty dictionary
//!   (`Dictionary_Missing` or a path-prefixed parse error; mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Only the `surfaces` array is read; other dictionary keys are ignored.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

/// Reads `<WaterDir>/Dictionary.json` `surfaces` into exact deduplicated names.
///
/// # Errors
///
/// Returns `Dictionary_Missing` when the file is absent, unreadable or has no
/// surfaces, and a path-prefixed error when the JSON is malformed.
pub fn Fn(WaterDir:&Path) -> Result<BBTreeSet<String>, String> {
	let Path = WaterDir.join("Dictionary.json");

	let Out = Hosted::Dictionary::Read_Checked(&Path).map_err(|Error| {
		match &Error {
			Hosted::Dictionary::Error::Read(_) => {
				format!("Dictionary_Missing: {}", Path.display())
			},

			_ => format!("{}: {}", Path.display(), Error.Message()),
		}
	})?;

	if Out.is_empty() {
		return Err(format!("Dictionary_Missing: {}", Path.display()));
	}

	Ok(Out)
}
