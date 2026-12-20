//! # Harness::Harness::CDP: filtered CDP and renderer events sidecar
//!
//! ## Contract
//!
//! - `Fn(Context, Events) -> Result<Value, String>`: filters
//!   `Events["drained"][*]["events"]` rows whose `Hosted::ProcessKind::Fn` is
//!   `CDP` or `Renderer` and emits `{counts, digest, events, port, targets,
//!   waterDir}`; `counts` carries the `cdp`, `renderer` and total `events`
//!   counts, `targets` are sorted and deduplicated, and `digest` is the SHA-256
//!   of the compact serialised `events` array.
//! - `Write(Context, Events) -> Result<Value, String>`: runs `Fn` and writes
//!   `<WaterDir>/Harness/CDP.json` through `Hosted::JSON::Write`.
//! - Refuses a malformed events document (missing `drained` or row arrays) with
//!   a path-prefixed error and an unwritable sidecar as `CDP_Write_Failed:
//!   <error>` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Reads the in-memory `Events::Fn` document; it does not attach a CDP socket
//!   or re-read `Harness/Events.json`.
//! - `events` rows are cloned verbatim and keep the drained order; only
//!   `targets` are sorted.

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use super::Events;

/// Sidecar path under the harness output root.
pub fn Path(WaterDir:&Path) -> PathBuf {

	WaterDir.join("Harness").join("CDP.json")
}

/// Builds the filtered CDP and renderer events document.
///
/// # Errors
///
/// Returns a path-prefixed error when `drained` or one of its `events` arrays
/// is missing or malformed, or `CDP_Digest_Failed` when serialisation fails.
pub fn Fn(
	Context:&Events::Context<'_>,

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
			let Port = Row.get("Port").and_then(Value::as_str).unwrap_or("");

			let Flow = Row.get("Flow").and_then(Value::as_str).unwrap_or("");

			match Hosted::ProcessKind::Fn(Port, Flow) {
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

	let Digest = Hosted::Digest::Bytes_Fn(Compact.as_bytes());

	let Targets = Targets_Of(EventsValue);

	Ok(json!({
		"counts": {
			"cdp": CDP_Count,
			"events": Selected.len(),
			"renderer": Renderer_Count
		},
		"digest": Digest,
		"events": Selected,
		"port": Context.Port,
		"targets": Targets,
		"waterDir": Context.WaterDir.to_string_lossy().to_string()
	}))
}

/// Builds and writes `<WaterDir>/Harness/CDP.json`.
///
/// # Errors
///
/// Returns the `Fn` refusal or `CDP_Write_Failed: <error>` when the sidecar
/// cannot be written.
pub fn Write(
	Context:&Events::Context<'_>,

	EventsValue:&Value,
) -> Result<Value, String> {

	let Value = Fn(Context, EventsValue)?;

	let File = Path(Context.WaterDir);

	Hosted::JSON::Write(&File, &Value)
		.map_err(|Error| format!("CDP_Write_Failed: {Error}"))?;

	Ok(Value)
}

/// Sorted, deduplicated target URLs from the events metadata.
fn Targets_Of(Value:&Value) -> Vec<String> {

	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	if let Some(Targets) = Value.get("targets").and_then(Value::as_array) {
		for Item in Targets.iter() {
			if let Some(Text) = Item.as_str() {
				if !Text.is_empty() {
					Out.insert(Text.to_string());
				}
			}
		}
	}

	if Out.is_empty() {
		if let Some(Drained) = Value.get("drained").and_then(Value::as_array) {
			for Item in Drained.iter() {
				if let Some(Text) = Item.get("target").and_then(Value::as_str) {
					if !Text.is_empty() {
						Out.insert(Text.to_string());
					}
				}
			}
		}
	}

	Out.into_iter().collect()
}
