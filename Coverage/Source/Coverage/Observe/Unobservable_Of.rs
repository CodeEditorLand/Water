//! # Coverage::Coverage::Observe::Unobservable_Of: unobservable surfaces
//!
//! ## Contract
//!
//! - `Fn(WaterDir) -> Result<BBTreeSet<String>, String>`: reads optional
//!   `<WaterDir>/Unobservable.json` rows `{Surface, Witness}` (a JSON array)
//!   and returns the classified surfaces; refuses a non-array shape, a
//!   non-string or empty `Surface`, or a missing/empty `Witness`.
//!
//! ## Limits
//!
//! - A missing file yields an empty set.

/// Reads optional `<WaterDir>/Unobservable.json` rows `{Surface, Witness}`
/// (a JSON array) and returns the classified surfaces.
pub(crate) fn Fn(WaterDir:&Path) -> Result<BBTreeSet<String>, String> {

	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	let Path = WaterDir.join("Unobservable.json");

	if !Path.is_file() {
		return Ok(Out);
	}

	let Text = Hosted::File::Read::Fn(&Path)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Value = Hosted::JSON::Parse::Fn(&Text)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Rows = Value.as_array().ok_or_else(|| {
		format!("{}: expected an array of unobservable rows", Path.display())
	})?;

	for (Index, Row) in Rows.iter().enumerate() {
		let Surface = Row
			.get("Surface")
			.and_then(|Item| Item.as_str())
			.filter(|Item| !Item.trim().is_empty())
			.ok_or_else(|| {
				format!(
					"{}: unobservable row {} missing non-empty string `Surface`",

					Path.display(),

					Index
				)
			})?;

		if Row
			.get("Witness")
			.and_then(|Item| Item.as_str())
			.map(|Item| Item.trim().is_empty())
			.unwrap_or(true)

		{
			return Err(format!(
				"{}: unobservable row {} missing non-empty string `Witness`",

				Path.display(),

				Index
			));
		}

		Insert::Fn(&mut Out, Surface);
	}

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use crate::Coverage::Support::Insert;
