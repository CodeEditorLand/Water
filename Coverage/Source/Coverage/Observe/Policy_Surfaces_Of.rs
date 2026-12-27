//! # Coverage::Coverage::Observe::Policy_Surfaces_Of: policy surface names
//!
//! ## Contract
//!
//! - `Fn(WaterDir) -> Result<BBTreeSet<String>, String>`: reads
//!   `<WaterDir>/Policy.json` `surfaces[].Surface` names.
//! - Refuses malformed `Policy.json` with the file path (mechanism: `Result`).
//!
//! ## Limits
//!
//! - A missing `Policy.json` yields an empty set.

/// Reads `<WaterDir>/Policy.json` `surfaces[].Surface` names.
pub(crate) fn Fn(WaterDir:&Path) -> Result<BBTreeSet<String>, String> {
	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	let Path = WaterDir.join("Policy.json");

	let Ok(Text) = Hosted::File::Read::Fn(&Path) else {
		return Ok(Out);
	};

	let Value = Hosted::JSON::Parse::Fn(&Text)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Rows = Value
		.get("surfaces")
		.and_then(|Item| Item.as_array())
		.ok_or_else(|| {
			format!("{}: missing array `surfaces`", Path.display())
		})?;

	for Row in Rows {
		if let Some(Name) = Row.get("Surface").and_then(|Item| Item.as_str()) {
			Insert::Fn(&mut Out, Name);
		}
	}

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use crate::Coverage::Support::Insert;
