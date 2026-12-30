//! # Harness::Harness::Stage::CDP::Fn: Fn
//!
//! ## Contract
//!
//! - Leaf `Fn` of `Harness::Harness::Stage::CDP`; the parent router contract
//!   applies.

/// Builds the filtered CDP and renderer events document.
///
/// # Errors
///
/// Returns a path-prefixed error when `drained` or one of its `events` arrays
/// is missing or malformed, or `CDP_Digest_Failed` when serialisation fails.
pub fn Fn(
	Context:&Events::Context::Struct<'_>,

	EventsValue:&Value,
) -> Result<Value, String> {

	let EventsPath = Context.WaterDir.join("Harness").join("Events.json");

	let Drained =
		EventsValue.get("drained").and_then(Value::as_array).ok_or_else(
			|| format!("{}: expected drained events", EventsPath.display()),
		)?;

	let mut Selected:Vec<Value> = Vec::new();

	let mut CDP_Count = 0u64;

	let mut Renderer_Count = 0u64;

	for Entry in Drained.iter() {
		let Items =
			Entry.get("events").and_then(Value::as_array).ok_or_else(|| {
				format!(
					"{}: expected drained events array",

					EventsPath.display()
				)
			})?;

		for Row in Items.iter() {
			let Flow = Row.get("Flow").and_then(Value::as_str).unwrap_or("");

			match Hosted::ProcessKind::Fn(
				Row.get("Port").and_then(Value::as_str).unwrap_or(""),

				Flow,
			) {
				"CDP" => {
					CDP_Count += 1;

					Selected.push(Row.clone());
				},

				"Renderer" => {
					Renderer_Count += 1;

					Selected.push(Row.clone());
				},

				_ => {},
			}
		}
	}

	let Compact = serde_json::to_string(&Selected)
		.map_err(|Error| format!("CDP_Digest_Failed: {Error}"))?;

	Ok(json!({
		"counts": {
			"cdp": CDP_Count,
			"events": Selected.len(),
			"renderer": Renderer_Count
		},
		"digest": Hosted::Digest::Bytes::Fn(Compact.as_bytes()),
		"events": Selected,
		"port": Context.Port,
		"targets": Core::Input::Events::Targets::Fn(EventsValue),
		"waterDir": Context.WaterDir.to_string_lossy().to_string()
	}))
}

use serde_json::{Value, json};

use crate::Harness::Output::Events;
