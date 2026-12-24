//! # Emit::Tables::Read::Shortcut_Rows: Reads and validates `<WaterDir>/Shortcuts.json` into entry rows
//!
//! ## Contract
//!
//! - Leaf `Read::Shortcut_Rows` of `Emit::Tables`; the parent router contract applies.

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use serde_json::Value;
use Syntactic::TypeScript::Machine;

use crate::Tables::Field::Read_Optional::Fn as Read_Optional;
use crate::Tables::Row::ShortcutRow::Struct as ShortcutRow;
use crate::Tables::Field::Text_Field::Fn as Text_Field;

/// Reads and validates `<WaterDir>/Shortcuts.json` into entry rows.
pub(crate) fn Fn(WaterDir:&Path) -> Result<Option<Vec<ShortcutRow>>, String> {
	let Some(Value) =
		Read_Optional(WaterDir, "Shortcuts.json", "Shortcuts_Invalid")?
	else {
		return Ok(None);
	};

	let List = Value
		.get("shortcuts")
		.and_then(Value::as_array)
		.ok_or_else(|| "Shortcuts_Invalid:shortcuts".to_string())?;

	let mut Rows = Vec::new();

	for Item in List {
		let Surface = Text_Field(Item, "Surface", "Shortcuts_Invalid")?;

		if Surface.is_empty() {
			return Err("Shortcuts_Invalid:empty_surface".into());
		}

		let Provider = Item
			.get("Provider")
			.and_then(Value::as_str)
			.unwrap_or("Native")
			.to_string();

		if Provider.is_empty() {
			return Err("Shortcuts_Invalid:provider".into());
		}

		let Kind = Item
			.get("Kind")
			.and_then(Value::as_str)
			.unwrap_or("pure")
			.to_string();

		if !matches!(Kind.as_str(), "default" | "grammar" | "handler" | "pure")
		{
			return Err(format!("Shortcuts_Invalid:kind:{}", Kind));
		}

		let Entries = Item
			.get("Entries")
			.and_then(Value::as_array)
			.ok_or_else(|| "Shortcuts_Invalid:Entries".to_string())?;

		for Entry in Entries {
			let Args = Text_Field(Entry, "Args", "Shortcuts_Invalid")?;

			if Args.is_empty() {
				continue;
			}

			Rows.push(ShortcutRow {
				Args,

				Kind:Kind.clone(),

				Provider:Provider.clone(),

				Result:Text_Field(Entry, "Result", "Shortcuts_Invalid")?,

				Surface:Surface.clone(),
			});
		}
	}

	Rows.sort_by(|Left, Right| {
		Left.Surface
			.cmp(&Right.Surface)
			.then_with(|| Left.Args.cmp(&Right.Args))
			.then_with(|| Left.Result.cmp(&Right.Result))
			.then_with(|| Left.Kind.cmp(&Right.Kind))
			.then_with(|| Left.Provider.cmp(&Right.Provider))
	});

	Rows.dedup_by(|Left, Right| {
		Left.Surface == Right.Surface
			&& Left.Args == Right.Args
			&& Left.Result == Right.Result
			&& Left.Kind == Right.Kind
			&& Left.Provider == Right.Provider
	});

	Ok(Some(Rows))
}
