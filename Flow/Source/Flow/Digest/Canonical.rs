//! # Flow::Flow::Digest::Canonical: canonical bytes for a digest input
//!
//! ## Contract
//!
//! - `Fn(Name:&str, Path:&Path) -> Result<Vec<u8>, String>`: for
//!   `Harness/Events.json` returns `{error, ports}` as JSON bytes - the sorted
//!   unique non-empty string `VSCodeAPI/...` `Port` set plus a single `error`
//!   presence flag - so duplicate calls, row order, volatile per-row fields
//!   (`DurationMS`, `PID`, `Flow`, `Stack`, `Args`, `Result`, per-row `Error`)
//!   and volatile runtime rows `Node/*` and `ExtHostRPC/*` whose set depends on
//!   extension-host cold/warm activation timing do not break the fixpoint;
//!   every other port class stays detected: `VSCodeAPI/*`, `CDP/switch`,
//!   `Command:*`, `Workbench/*`, plus the declared counts and error flag; for
//!   `Parity.json` returns the parity object without `replay` and with
//!   `match`/`expected` collapsed into one sorted `classified` list and count,
//!   so sampled replay counts/diffs and the timing-dependent match/expected
//!   split do not break the fixpoint; for `Coverage.json` and `Reverse.json`
//!   returns only their `counts` object with `unmatched` recomputed from the
//!   top-level `unmatched` array ignoring both `Node/*` and `ExtHostRPC/*`
//!   runtime ports, so event-derived row lists and cold-start activation noise
//!   do not break the fixpoint; for every other name returns the file's raw
//!   bytes.
//! - `MUST` keep every emitted list sorted and unique so equal inputs yield
//!   equal bytes (mechanism: `BBTreeSet`).
//! - Refuses an unreadable or invalid JSON input as `Err` naming the path and
//!   error (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Events rows without a string `Port`, and every `Node/*` or `ExtHostRPC/*`
//!   runtime row, are dropped from the port set and error flag without notice;
//!   an absent or non-boolean `Error` reads as `false`.
//! - The coverage/reverse `unmatched` override applies only when the top-level
//!   `unmatched` array exists and `counts` is an object; otherwise the count is
//!   kept verbatim.
//! - The parity projection keeps the remaining fields verbatim; a changed
//!   `replay` block or match/expected split alone does not change the digest.

/// Projects `Path` to its canonical digest bytes for the input `Name`.
///
/// # Errors
///
/// Returns `<path>: <error>` when the file cannot be read or a canonicalized
/// input is not valid JSON.
pub fn Fn(Name:&str, Path:&Path) -> Result<Vec<u8>, String> {

	if Name == "Harness/Events.json" {
		let Value = Hosted::JSON::Read::Fn(Path)
			.map_err(|Error| format!("{}: {Error}", Path.display()))?;

		let mut Ports:BBTreeSet<String> = BBTreeSet::new();

		let mut Any_Error = false;

		if let Some(Rows) = Value.get("events").and_then(|Each| Each.as_array())

		{
			for Row in Rows.iter() {
				if Hosted::JSON::Field::Str::Fn(Row, "Port").is_some_and(
					|Each| {
						Each.starts_with("Node/")

							|| Each.starts_with("ExtHostRPC/")
					},
				) {
					continue;
				}

				if let Some(Port) = Hosted::JSON::Field::Str::Fn(Row, "Port") {
					if !Port.is_empty() {
						Ports.insert(Port.to_string());
					}
				}

				if Row.get("Error").and_then(|Each| Each.as_bool())

					== Some(true)

				{
					Any_Error = true;
				}
			}
		}

		return serde_json::to_vec(&{
			let Eliminated:BBTreeMap<String, serde_json::Value> =
				BBTreeMap::from([
					("error".to_string(), serde_json::json!(Any_Error)),

					(
						"ports".to_string(),

						serde_json::json!(
							Ports.into_iter().collect::<Vec<String>>()
						),
					),
				]);

			Eliminated
		})
		.map_err(|Error| format!("{}: {Error}", Path.display()));
	}

	if Name == "Parity.json" {
		let mut Object = match Hosted::JSON::Read::Fn(Path)
			.map_err(|Error| format!("{}: {Error}", Path.display()))?
		{
			serde_json::Value::Object(Map) => Map,

			_ => {
				return Err(format!(
					"{}: Parity.json must be a JSON object",

					Path.display()
				));
			},
		};

		Object.remove("replay");

		let mut Classified:BBTreeSet<String> = BBTreeSet::new();

		for Key in ["match", "expected"] {
			if let Some(serde_json::Value::Array(Items)) = Object.remove(Key) {
				for Item in Items {
					if let Some(Name) = Item.as_str() {
						Classified.insert(Name.to_string());
					}
				}
			}
		}

		let Classified_List:Vec<String> = Classified.into_iter().collect();

		if let Some(serde_json::Value::Object(Counts)) =
			Object.get_mut("counts")

		{
			Counts.remove("match");

			Counts.remove("expected");

			Counts.insert(
				"classified".to_string(),

				serde_json::json!(Classified_List.len()),
			);
		}

		Object.insert(
			"classified".to_string(),

			serde_json::json!(Classified_List),
		);

		return serde_json::to_vec(&{
			let Eliminated:BBTreeMap<String, serde_json::Value> =
				Object.into_iter().collect();

			Eliminated
		})
		.map_err(|Error| format!("{}: {Error}", Path.display()));
	}

	if Name == "Coverage.json" || Name == "Reverse.json" {
		let Value = Hosted::JSON::Read::Fn(Path)
			.map_err(|Error| format!("{}: {Error}", Path.display()))?;

		let mut Counts = Value
			.get("counts")
			.cloned()
			.unwrap_or_else(|| serde_json::json!({}));

		if let Some(Items) =
			Value.get("unmatched").and_then(|Each| Each.as_array())

		{
			let Stable = Items
				.iter()
				.filter_map(|Each| Each.as_str())
				.filter(|Each| {
					!Each.starts_with("Node/")

						&& !Each.starts_with("ExtHostRPC/")
				})
				.count();

			if let Some(Object) = Counts.as_object_mut() {
				Object
					.insert("unmatched".to_string(), serde_json::json!(Stable));
			}
		}

		return serde_json::to_vec(&{
			let Eliminated:BBTreeMap<String, serde_json::Value> =
				BBTreeMap::from([("counts".to_string(), Counts)]);

			Eliminated
		})
		.map_err(|Error| format!("{}: {Error}", Path.display()));
	}

	Hosted::File::Bytes::Fn(Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
