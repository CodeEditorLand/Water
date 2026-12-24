//! # Emit::Tables::Read::UI_Rows: Reads and validates `<WaterDir>/UI.json` into sorted scenario rows
//!
//! ## Contract
//!
//! - Leaf `Read::UI_Rows` of `Emit::Tables`; the parent router contract applies.

/// Reads and validates `<WaterDir>/UI.json` into sorted scenario rows.
pub(crate) fn Fn(WaterDir:&Path) -> Result<Option<UI>, String> {
	let Some(Value) = Read_Optional(WaterDir, "UI.json", "UI_Invalid")? else {
		return Ok(None);
	};

	let List = Value
		.get("scenarios")
		.and_then(Value::as_array)
		.ok_or_else(|| "UI_Invalid:scenarios".to_string())?;

	let mut Rows = Vec::new();

	let mut Seen:BBTreeSet<String> = BBTreeSet::new();

	for Item in List {
		let ID = Text_Field(Item, "Id", "UI_Invalid")?;

		if ID.is_empty() {
			return Err("UI_Invalid:empty_id".into());
		}

		let Kind = Text_Field(Item, "Kind", "UI_Invalid")?;

		if !matches!(Kind.as_str(), "command" | "menu" | "view") {
			return Err(format!("UI_Invalid:kind:{}", Kind));
		}

		let Command = Text_Field(Item, "Command", "UI_Invalid")?;

		if Command.is_empty() {
			return Err(format!("UI_Invalid:command:{}", ID));
		}

		let Container = Optional_Text(Item, "Container", "UI_Invalid")?;

		let Menu = Optional_Text(Item, "Menu", "UI_Invalid")?;

		let Title = Optional_Text(Item, "Title", "UI_Invalid")?;

		let View = Optional_Text(Item, "View", "UI_Invalid")?;

		if !Seen.insert(ID.clone()) {
			return Err(format!("UI_Invalid:duplicate:{}", ID));
		}

		Rows.push(UIRow { Command, Container, ID, Kind, Menu, Title, View });
	}

	Rows.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	Ok(Some(UI { Rows }))
}

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use serde_json::Value;
use Syntactic::TypeScript::Machine;

use crate::Tables::Field::Optional_Text::Fn as Optional_Text;
use crate::Tables::Field::Read_Optional::Fn as Read_Optional;
use crate::Tables::Field::Text_Field::Fn as Text_Field;
use crate::Tables::Row::UI::Struct as UI;
use crate::Tables::Row::UIRow::Struct as UIRow;
