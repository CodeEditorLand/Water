//! # Events::Serialize: rows to JSON array text
//!
//! ## What this is
//!
//! `serde_json` over `Row::Struct` with the wire keys `Port`, `ArgsBytes`,
//! `ResultBytes`, `DurationMS`, `Error`, `Flow`, `Stack`, `PID`.
//!
//! ## What it refuses
//!
//! - A serialization failure: returned as `Err`.

/// Serializes rows to a JSON array string.
pub fn Fn(Rows:&[crate::Row::Struct]) -> Result<String, String> {
	let Items:Vec<serde_json::Value> = Rows
		.iter()
		.map(|Row| {
			serde_json::json!({
				"ArgsBytes": Row.ArgsBytes,
				"DurationMS": Row.DurationMS,
				"Error": Row.Error,
				"Flow": Row.Flow,
				"PID": Row.PID,
				"Port": Row.Port,
				"ResultBytes": Row.ResultBytes,
				"Stack": Row.Stack
			})
		})
		.collect();

	serde_json::to_string(&Items).map_err(|Error| Error.to_string())
}
