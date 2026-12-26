//! # Reverse::Reverse::Input::Observed_Of: Observed Of
//!
//! ## Contract
//!
//! - Leaf `Observed_Of` of `Reverse::Reverse::Input`; the parent router
//!   contract applies.

/// Observed normalized surfaces and raw unmatched ports from the events file.
pub(in crate::Reverse) fn Fn(
	WaterDir:&Path,

	Schema:&BBTreeSet<String>,

	Dictionary:&BBTreeSet<String>,
) -> Result<(BBTreeSet<String>, BBTreeSet<String>), String> {

	let Path = Core::Input::Events::Events::Fn(WaterDir)?;

	let Text = Hosted::File::Read::Fn(&Path)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Value = Hosted::JSON::Parse::Fn(&Text)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Rows = Core::Input::Events::Rows::Fn(&Path, &Value)?;

	let mut Observed:BBTreeSet<String> = BBTreeSet::new();

	let mut Unmatched:BBTreeSet<String> = BBTreeSet::new();

	for (Index, Row) in Rows.iter().enumerate() {
		let Port = Row.get("Port").and_then(|Item| Item.as_str()).ok_or_else(
			|| {
				format!(
					"{}: event {} missing string `Port`",

					Path.display(),

					Index
				)
			},
		)?;

		if Port.is_empty() {
			return Err(format!(
				"{}: event {} has an empty `Port`",

				Path.display(),

				Index
			));
		}

		match crate::Identity::Preferred::Fn(Port, Schema, Dictionary) {
			Some(Name) => {
				Observed.insert(Name);
			},

			None => {
				Unmatched.insert(Port.to_string());
			},
		}
	}

	Ok((Observed, Unmatched))
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
