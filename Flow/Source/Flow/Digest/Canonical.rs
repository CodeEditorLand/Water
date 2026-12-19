//! # Flow::Flow::Digest::Canonical: canonical bytes for a digest input
//!
//! ## Contract
//!
//! - `Fn(Name:&str, Path:&Path) -> Result<Vec<u8>, String>`: for
//!   `Harness/events.json` returns the sorted `(Port, Error)` multiset as JSON
//!   bytes, so volatile per-row fields (`DurationMS`, `PID`, `Flow`) do not
//!   break the fixpoint; for every other name returns the file's raw bytes.
//! - `MUST` keep the multiset sorted so equal events yield equal bytes
//!   (mechanism: `Vec::sort`).
//! - Refuses an unreadable or invalid JSON input as `Err` naming the path and
//!   error (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `Harness/events.json` is not in `Files::Entries`, so the projection is
//!   reached only when a caller names it.
//! - Rows without a string `Port` are dropped from the multiset without notice;
//!   a missing `Error` reads as `false`.

use std::path::Path;

/// Projects `Path` to its canonical digest bytes for the input `Name`.
///
/// # Errors
///
/// Returns `<path>: <error>` when the file cannot be read or the events file
/// is not valid JSON.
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
