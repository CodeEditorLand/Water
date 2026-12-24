//! # Emit::Cocoon::Protocol::Read_Observed: Reads observed `MainThread` method pairs from `Harness/Events.json`
//!
//! ## Contract
//!
//! - Leaf `Protocol::Read_Observed` of `Emit::Cocoon`; the parent router contract applies.

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use serde_json::Value;

use crate::Cocoon::Protocol::Parse_Json::Fn as Parse_Json;
use crate::Cocoon::Protocol::Resolve_Shape::Fn as Resolve_Shape;

/// Reads observed `MainThread` method pairs from `Harness/Events.json`.
///
/// A missing `Harness/Events.json` yields no observations; a malformed file
/// still refuses as `Events_Invalid:<reason>`.
pub(crate) fn Fn(
	WaterDir:&Path,

	Shapes:&[(String, Vec<String>)],
) -> Result<BBTreeSet<String>, String> {
	let Path = WaterDir.join("Harness/Events.json");

	if !Path.is_file() {
		return Ok(BBTreeSet::new());
	}

	let Value = Parse_Json(&Path, "Events")?;

	let Events = Value
		.get("events")
		.and_then(Value::as_array)
		.ok_or_else(|| "Events_Invalid:events".to_string())?;

	let mut Known:BBTreeSet<String> = BBTreeSet::new();

	for (Shape, _) in Shapes.iter() {
		Known.insert(Shape.clone());
	}

	let mut Methods:BBTreeSet<String> = BBTreeSet::new();

	let mut Observed:BBTreeSet<String> = BBTreeSet::new();

	for (Shape, List) in Shapes.iter() {
		for Method in List.iter() {
			Methods.insert(format!("ExtHostRPC/{}/{}", Shape, Method));
		}
	}

	for Event in Events {
		let Port =
			Event.get("Port").and_then(Value::as_str).unwrap_or_default();

		if !Port.starts_with("ExtHostRPC/MainThread") {
			continue;
		}

		let Some(Index) = Port.find("/$") else {
			continue;
		};

		let Name = &Port["ExtHostRPC/".len()..Index];

		let Method = &Port[Index + 1..];

		let Some(Shape) = Resolve_Shape(Name, &Known) else {
			continue;
		};

		let Key = format!("ExtHostRPC/{}/{}", Shape, Method);

		if Methods.contains(&Key) {
			Observed.insert(Key);
		}
	}

	Ok(Observed)
}
