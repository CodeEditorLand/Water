//! # Core::Surface::Artifact::Load: read the shared identity table JSON
//!
//! ## Contract
//!
//! - `Fn(Path) -> Result<Vec<Entry>, String>` reads `SurfaceTable.json` and
//!   returns rows sorted by `ID`; every entry MUST carry a non-empty string
//!   `id`, `surface`, `kind` (`callable` or `field`), `namespace` and `name`
//!   plus boolean `declared`/`observed` (mechanism: `Result`).
//! - Refuses a missing/unreadable file, malformed JSON, a missing `surfaces`
//!   array or any malformed entry, naming the path and reason.
//!
//! ## Limits
//!
//! - Reads the generated JSON only; it does not regenerate or verify the Rust
//!   or TypeScript artifacts.

/// Reads and validates a generated `SurfaceTable.json`.
pub fn Fn(Path:&Path) -> Result<Vec<Entry>, String> {

	let Text = Hosted::File::Read::Fn(Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Value:Value = Hosted::JSON::Parse::Fn(&Text)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Items =
		Value.get("surfaces").and_then(|Each| Each.as_array()).ok_or_else(
			|| format!("{}: missing `surfaces` array", Path.display()),
		)?;

	let mut Out:Vec<Entry> = Vec::with_capacity(Items.len());

	for (Index, Item) in Items.iter().enumerate() {
		let Object = Item.as_object().ok_or_else(|| {
			format!("{}: surfaces[{Index}] is not an object", Path.display())
		})?;

		let Text = |Key:&str| -> Result<String, String> {
			Object
				.get(Key)
				.and_then(|Each| Each.as_str())
				.filter(|Each| !Each.is_empty())
				.map(str::to_string)
				.ok_or_else(|| {
					format!(
						"{}: surfaces[{Index}].{Key} is not a non-empty string",

						Path.display()
					)
				})
		};

		let Bool = |Key:&str| -> Result<bool, String> {
			Object.get(Key).and_then(|Each| Each.as_bool()).ok_or_else(|| {
				format!(
					"{}: surfaces[{Index}].{Key} is not a boolean",

					Path.display()
				)
			})
		};

		let Kind = match Text("kind")?.as_str() {
			"callable" => Kind::Enum::Callable,

			"field" => Kind::Enum::Field,

			Other => {
				return Err(format!(
					"{}: surfaces[{Index}].kind `{Other}` is not callable or \
					 field",
					Path.display()
				));
			},
		};

		Out.push(Entry {
			ID:Text("id")?,

			Surface:Text("surface")?,

			Kind,

			Namespace:Text("namespace")?,

			Name:Text("name")?,

			Declared:Bool("declared")?,

			Observed:Bool("observed")?,
		});
	}

	Out.sort();

	Ok(Out)
}

use std::path::Path;

use serde_json::Value;

use super::Entry::Struct as Entry;

use crate::Surface::Identity::Kind;
