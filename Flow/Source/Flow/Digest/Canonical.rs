//! # WaterFlow::Flow::Digest::Canonical: canonical bytes for a digest input
//!
//! ## What this is
//!
//! `Harness/events.json` is projected to its sorted `(Port, Error)` multiset so
//! volatile per-row fields (`DurationMS`, `PID`, `Flow` timing labels) do not
//! break the fixpoint; every other input is its raw bytes.
//!
//! ## What it refuses
//!
//! - Unreadable input: `Err` naming the file and error.

use std::path::Path;

pub fn Fn(Name:&str, Path:&Path) -> Result<Vec<u8>, String> {
	if Name == "Harness/events.json" {
		let Value = Hosted::JSON::Read(Path)
			.map_err(|Error| format!("{}: {Error}", Path.display()))?;

		let mut Items:Vec<(String, bool)> = Value
			.get("events")
			.and_then(|Each| Each.as_array())
			.map(|Rows| {
				Rows.iter()
					.filter_map(|Row| {
						let Port = Row.get("Port")?.as_str()?.to_string();

						let Error = Row
							.get("Error")
							.and_then(|Each| Each.as_bool())
							.unwrap_or(false);

						Some((Port, Error))
					})
					.collect()
			})
			.unwrap_or_default();

		Items.sort();

		return serde_json::to_vec(&Items)
			.map_err(|Error| format!("{}: {Error}", Path.display()));
	}

	Hosted::File::Bytes(Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))
}
