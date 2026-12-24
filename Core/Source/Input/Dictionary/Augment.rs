//! # Core::Input::Dictionary::Augment: augment Dictionary.json with observed surfaces
//!
//! ## Contract
//!
//! - `Fn(<WaterDir>) -> Result<usize, String>`: reads `Dictionary.json`,
//!   unions every observed surface from `Hosted::Coverage::ObservedIn::Fn`
//!   (`<WaterDir>/Coverage.json`, else `<WaterDir>/Target/Coverage.json`),
//!   drops every non-canonical bare name (keeping only
//!   `Hosted::Coverage::Canonical` path surfaces containing `/`), writes the
//!   sorted unique `surfaces` back to `Dictionary.json`, and returns the
//!   count.
//! - Refuses a missing, unreadable, malformed or empty dictionary
//!   (`Dictionary_Missing` or a path-prefixed parse error) and malformed
//!   coverage (path-prefixed error; mechanism: `Result`).
//!
//! ## Limits
//!
//! - Rewrites `Dictionary.json` sorted and deduplicated; duplicate entries in
//!   the prior file are not preserved.

/// Augments `<WaterDir>/Dictionary.json` with every observed surface from
/// `Coverage.json` and writes the sorted unique list back.
///
/// # Errors
///
/// Returns the same refusals as `super::Fn` for the dictionary and a
/// path-prefixed error when `Coverage.json` is malformed or unreadable.
pub fn Fn(WaterDir:&Path) -> Result<usize, String> {
	let Path = WaterDir.join("Dictionary.json");

	let mut Out = super::Fn(WaterDir)?;

	Out.extend(Hosted::Coverage::ObservedIn::Fn(WaterDir).map_err(
		|Error| {
			format!(
				"{}: {}",
				WaterDir.join("Coverage.json").display(),
				Error.Message()
			)
		},
	)?);

	Out.retain(|Name| Hosted::Coverage::Canonical::Fn(Name));

	let Surfaces:Vec<&String> = Out.iter().collect();

	Hosted::JSON::Write::Fn(
		&Path,
		&serde_json::json!({ "surfaces": Surfaces }),
	)?;

	Ok(Out.len())
}

use std::path::Path;
