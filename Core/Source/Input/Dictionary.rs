//! # Core::Input::Dictionary: Dictionary.json surface reader
//!
//! ## Contract
//!
//! - `Fn(<WaterDir>) -> Result<BBTreeSet<String>, String>`: reads
//!   `<WaterDir>/Dictionary.json` `surfaces` into exact deduplicated names via
//!   `Surface::Dictionary_Checked`.
//! - `Augment::Fn(<WaterDir>) -> Result<usize, String>`: reads
//!   `Dictionary.json`, unions every observed surface from
//!   `Hosted::Coverage::ObservedIn::Fn` (`<WaterDir>/Coverage.json`, else
//!   `<WaterDir>/Target/Coverage.json`), drops every non-canonical bare name
//!   (keeping only `Hosted::Coverage:: Canonical` path surfaces containing
//!   `/`), writes the sorted unique `surfaces` back to `Dictionary.json`, and
//!   returns the count.
//! - Refuses a missing, unreadable, malformed or empty dictionary
//!   (`Dictionary_Missing` or a path-prefixed parse error; mechanism: `Result`)
//!   and malformed coverage in `Augment` (path-prefixed error).
//!
//! ## Limits
//!
//! - Only the `surfaces` array is read; other dictionary keys are ignored.
//! - `Augment` rewrites `Dictionary.json` sorted and deduplicated; duplicate
//!   entries in the prior file are not preserved.

pub mod Augment;

/// Reads `<WaterDir>/Dictionary.json` `surfaces` into exact deduplicated names.
///
/// # Errors
///
/// Returns `Dictionary_Missing` when the file is absent, unreadable or has no
/// surfaces, and a path-prefixed error when the JSON is malformed.
pub fn Fn(WaterDir:&Path) -> Result<BBTreeSet<String>, String> {

	let Path = WaterDir.join("Dictionary.json");

	let Out = Hosted::Dictionary::ReadChecked::Fn(&Path).map_err(|Error| {
		match &Error {
			Hosted::Dictionary::Error::Enum::Read(_) => {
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

use std::path::Path;

use bbtree::unsync::BBTreeSet;
