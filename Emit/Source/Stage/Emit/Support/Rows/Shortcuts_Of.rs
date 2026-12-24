//! # Emit::Emit::Support::Rows::Shortcuts_Of: read Shortcuts.json
//!
//! ## Contract
//!
//! - `Fn(WaterDir) -> Result<BBTreeMap<String, ShortcutRow::Struct>, String>`:
//!   reads `<WaterDir>/Shortcuts.json` when present into sorted shortcut rows.
//!   Missing file yields an empty map; malformed JSON refuses before any write.
//!
//! ## Limits
//!
//! - Keeps only `Provider == "Native"` rows with a non-empty `Surface` and
//!   `Args`.

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::ShortcutRow;

/// Reads `<WaterDir>/Shortcuts.json` when present into sorted shortcut rows.
/// Missing file yields an empty map; malformed JSON refuses before any write.
pub(in super::super::super) fn Fn(
	WaterDir:&Path,
) -> Result<BBTreeMap<String, ShortcutRow::Struct>, String> {
	let Path = WaterDir.join("Shortcuts.json");

	let Some(Text) = Hosted::File::ReadOptional::Fn(&Path) else {
		return Ok(BBTreeMap::new());
	};

	let Value = Tabular::Record::JSON::Decode::Parse::Fn(&Text)?;

	let List = Value
		.get("shortcuts")
		.and_then(|Item| Item.as_array())
		.cloned()
		.unwrap_or_default();

	let mut Out:BBTreeMap<String, ShortcutRow::Struct> = BBTreeMap::new();

	for Item in List {
		let Surface =
			Item.get("Surface").and_then(|Item| Item.as_str()).unwrap_or("");

		let Provider = Item
			.get("Provider")
			.and_then(|Item| Item.as_str())
			.unwrap_or("Native");

		if Surface.is_empty() || Provider != "Native" {
			continue;
		}

		let Kind =
			Item.get("Kind").and_then(|Item| Item.as_str()).unwrap_or("pure");

		let Row = Out.entry(Surface.to_string()).or_insert_with(|| {
			ShortcutRow::Struct {
				Kind:Kind.to_string(),

				Entries:BBTreeSet::new(),
			}
		});

		if Row.Kind.is_empty() {
			Row.Kind = Kind.to_string();
		}

		let Entries = Item
			.get("Entries")
			.and_then(|Item| Item.as_array())
			.cloned()
			.unwrap_or_default();

		for Entry in Entries {
			let Args =
				Entry.get("Args").and_then(|Item| Item.as_str()).unwrap_or("");

			let Result = Entry
				.get("Result")
				.and_then(|Item| Item.as_str())
				.unwrap_or("");

			if Args.is_empty() {
				continue;
			}

			Row.Entries.insert((Args.to_string(), Result.to_string()));
		}
	}

	Ok(Out)
}
