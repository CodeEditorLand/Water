//! # Emit::SurfaceTree::Read::Read_Rows: Reads and validates `<WaterDir>/SurfaceTable.json` into id-sorted rows
//!
//! ## Contract
//!
//! - Leaf `Read::Read_Rows` of `Emit::SurfaceTree`; the parent router contract applies.

use std::path::Path;
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::Value;
use Syntactic::TypeScript::Machine;

use crate::SurfaceTree::Read::Field::Fn as Field;
use crate::SurfaceTree::Read::Flag::Fn as Flag;
use crate::SurfaceTree::Read::Row::Struct as Row;

/// Reads and validates `<WaterDir>/SurfaceTable.json` into id-sorted rows.
pub(crate) fn Fn(WaterDir:&Path) -> Result<Vec<Row>, String> {
	let Path = WaterDir.join("SurfaceTable.json");

	let Text = Hosted::File::Read::Fn(&Path)
		.map_err(|_| format!("SurfaceTable_Missing:{}", Path.display()))?;

	let Value = Hosted::JSON::Parse::Fn(&Text)
		.map_err(|Error| format!("SurfaceTable_Invalid:{}", Error))?;

	let List = Value
		.get("surfaces")
		.and_then(Value::as_array)
		.ok_or_else(|| "SurfaceTable_Invalid:surfaces".to_string())?;

	let mut Rows:BBTreeMap<String, Row> = BBTreeMap::new();

	for Item in List.iter() {
		let ID = Field(Item, "id")?;

		let Surface = Field(Item, "surface")?;

		let Kind = Field(Item, "kind")?;

		let Namespace = Field(Item, "namespace")?;

		let Name = Field(Item, "name")?;

		let Declared = Flag(Item, "declared")?;

		let Observed = Flag(Item, "observed")?;

		if ID.is_empty() || Surface.is_empty() {
			return Err("SurfaceTable_Invalid:empty_id".into());
		}

		if Kind != "callable" && Kind != "field" {
			return Err(format!("SurfaceTable_Invalid:kind:{}", Kind));
		}

		let Row = Row {
			ID:ID.clone(),

			Surface,

			Kind,

			Namespace,

			Name,

			Declared,

			Observed,
		};

		if Rows.insert(ID.clone(), Row).is_some() {
			return Err(format!("SurfaceTable_Duplicate:{}", ID));
		}
	}

	Ok(Rows.into_values().collect())
}
