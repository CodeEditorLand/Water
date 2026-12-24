//! # Emit::Tables::Read::Protocol_Rows: Reads and validates `<WaterDir>/Protocol.json` into shapes and counts
//!
//! ## Contract
//!
//! - Leaf `Read::Protocol_Rows` of `Emit::Tables`; the parent router contract applies.

/// Reads and validates `<WaterDir>/Protocol.json` into shapes and counts.
pub(crate) fn Fn(WaterDir:&Path) -> Result<Option<Protocol>, String> {
	let Some(Value) =
		Read_Optional(WaterDir, "Protocol.json", "Protocol_Invalid")?
	else {
		return Ok(None);
	};

	let Methods = Value
		.get("shapeMethods")
		.and_then(Value::as_object)
		.ok_or_else(|| "Protocol_Invalid:shapeMethods".to_string())?;

	let mut Shapes = Vec::new();

	let mut Total = 0usize;

	for (Name, List) in Methods.iter() {
		if Name.is_empty() {
			return Err("Protocol_Invalid:empty_shape".into());
		}

		let Items = List
			.as_array()
			.ok_or_else(|| format!("Protocol_Invalid:methods:{}", Name))?;

		let mut Seen:BBTreeSet<String> = BBTreeSet::new();

		let mut Names = Vec::new();

		for Item in Items {
			let Method = Item
				.as_str()
				.map(str::to_string)
				.ok_or_else(|| format!("Protocol_Invalid:method:{}", Name))?;

			if Method.is_empty() {
				return Err(format!("Protocol_Invalid:empty_method:{}", Name));
			}

			if !Seen.insert(Method.clone()) {
				return Err(format!(
					"Protocol_Invalid:duplicate_method:{}:{}",
					Name, Method
				));
			}

			Names.push(Method);
		}

		Names.sort();

		Total += Names.len();

		Shapes.push(ProtocolShape { Methods:Names, Name:Name.clone() });
	}

	Shapes.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

	let ShapeNames = match Value.get("shapeNames") {
		None => Shapes.len(),

		Some(Item) => {
			let List = Item
				.as_array()
				.ok_or_else(|| "Protocol_Invalid:shapeNames".to_string())?;

			for Name in List {
				if Name.as_str().map(str::is_empty).unwrap_or(true) {
					return Err("Protocol_Invalid:shapeNames".into());
				}
			}

			List.len()
		},
	};

	let Counts = ProtocolCounts {
		DollarMethods:Count_Field(&Value, "dollarMethods", "Protocol_Invalid")?
			.unwrap_or(Total),

		ProxyIdentifiers:Count_Field(
			&Value,
			"proxyIdentifiers",
			"Protocol_Invalid",
		)?
		.unwrap_or(0),

		RegisterMethods:Count_Field(
			&Value,
			"registerMethods",
			"Protocol_Invalid",
		)?
		.unwrap_or(0),

		ShapeMethods:Shapes.len(),

		ShapeNames,

		Shapes:Count_Field(&Value, "shapes", "Protocol_Invalid")?
			.unwrap_or(Shapes.len()),
	};

	Ok(Some(Protocol { Counts, Shapes }))
}

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use serde_json::Value;
use Syntactic::TypeScript::Machine;

use crate::Tables::Field::Count_Field::Fn as Count_Field;
use crate::Tables::Row::Protocol::Struct as Protocol;
use crate::Tables::Row::ProtocolCounts::Struct as ProtocolCounts;
use crate::Tables::Row::ProtocolShape::Struct as ProtocolShape;
use crate::Tables::Field::Read_Optional::Fn as Read_Optional;
