//! # Emit::Tables::Read::Policy_Rows: Reads and validates `<WaterDir>/Policy.json`
//!
//! ## Contract
//!
//! - Leaf `Read::Policy_Rows` of `Emit::Tables`; the parent router contract applies.

/// Reads and validates `<WaterDir>/Policy.json`.
pub(crate) fn Fn(WaterDir:&Path) -> Result<Option<Vec<PolicyRow>>, String> {
	let Some(Value) = Read_Optional(WaterDir, "Policy.json", "Policy_Invalid")?
	else {
		return Ok(None);
	};

	let List = Value
		.get("surfaces")
		.and_then(Value::as_array)
		.ok_or_else(|| "Policy_Invalid:surfaces".to_string())?;

	let mut Rows = Vec::new();

	let mut Seen:BBTreeSet<String> = BBTreeSet::new();

	for Item in List {
		let Surface = Text_Field(Item, "Surface", "Policy_Invalid")?;

		if Surface.is_empty() {
			return Err("Policy_Invalid:empty_surface".into());
		}

		let Effect = Text_Field(Item, "Effect", "Policy_Invalid")?;

		if !matches!(
			Effect.as_str(),
			"External"
				| "Interactive"
				| "Mutating"
				| "Notify"
				| "Pure"
				| "Read"
		) {
			return Err(format!("Policy_Invalid:effect:{}", Effect));
		}

		let Strategy = Text_Field(Item, "Strategy", "Policy_Invalid")?;

		if !matches!(Strategy.as_str(), "Fuzz" | "Mock" | "Sandbox" | "Skip") {
			return Err(format!("Policy_Invalid:strategy:{}", Strategy));
		}

		let Channel = Text_Field(Item, "Channel", "Policy_Invalid")?;

		let Skip = Flag_Field(Item, "Skip", "Policy_Invalid")?;

		if !Seen.insert(Surface.clone()) {
			return Err(format!("Policy_Invalid:duplicate:{}", Surface));
		}

		Rows.push(PolicyRow { Channel, Effect, Skip, Strategy, Surface });
	}

	Rows.sort_by(|Left, Right| Left.Surface.cmp(&Right.Surface));

	Ok(Some(Rows))
}

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use serde_json::Value;
use Syntactic::TypeScript::Machine;

use crate::Tables::Field::Flag_Field::Fn as Flag_Field;
use crate::Tables::Row::PolicyRow::Struct as PolicyRow;
use crate::Tables::Field::Read_Optional::Fn as Read_Optional;
use crate::Tables::Field::Text_Field::Fn as Text_Field;
