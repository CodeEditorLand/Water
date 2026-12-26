//! # Parity::Parity::Fn::Load_Events: Load Events
//!
//! ## Contract
//!
//! - Leaf `Load_Events` of `Parity::Parity::Fn`; the parent router contract
//!   applies.

/// Normalizes every event row's `Port` schema-first against schema methods and
/// dictionary surfaces (with the Coverage canonical-port fallback) and groups
/// the call records by surface. Rows with an unknown port (including excluded
/// interface fields) are not declared surfaces and are skipped; rows without a
/// non-empty string `Port` refuse.
pub(super) fn Fn(
	Path:&Path,

	Shape_Of:&BBTreeMap<String, Vec<String>>,

	Proxy_Order:&[String],

	Schema:&BBTreeSet<String>,

	Dictionary:&BBTreeSet<String>,
) -> Result<BBTreeMap<String, Vec<Record>>, String> {

	let Text = Hosted::File::Read::Fn(Path)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Value = Hosted::JSON::Parse::Fn(&Text)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Rows = Core::Input::Events::Rows::Fn(Path, &Value)?;

	let mut Out:BBTreeMap<String, Vec<Record>> = BBTreeMap::new();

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

		let Some(Surface) = Normalize_Event_Port::Fn(
			Port,

			Schema,

			Dictionary,

			Shape_Of,

			Proxy_Order,
		) else {
			continue;
		};

		let Parsed =
			Events::Record::Row::Struct::From_Value(Row).map_err(|Error| {
				format!("{}: event {}: {}", Path.display(), Index, Error)
			})?;

		let Record = Record {
			ArgsBytes:Parsed.ArgsBytes,

			ResultBytes:Parsed.ResultBytes,

			Error:Parsed.Error,

			Flow:Parsed.Flow,

			Args:Parsed.Args,

			Result:Parsed.Result,
		};

		Out.entry(Surface).or_default().push(Record);
	}

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::Value;

use crate::Parity::Record::Struct as Record;

use super::Normalize_Event_Port;
