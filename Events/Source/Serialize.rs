//! # Events::Serialize: rows to JSON array text
//!
//! ## What this is
//!
//! `serde_json` over `Row::Struct` with the wire keys `Port`, `ArgsBytes`,
//! `ResultBytes`, `DurationMS`, `Error`, `Flow`, `Stack`, `Pid`.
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
				"Port": Row.Port,
				"ArgsBytes": Row.ArgsBytes,
				"ResultBytes": Row.ResultBytes,
				"DurationMS": Row.DurationMS,
				"Error": Row.Error,
				"Flow": Row.Flow,
				"Stack": Row.Stack,
				"Pid": Row.Pid
			})
		})
		.collect();

	serde_json::to_string(&Items).map_err(|Error| Error.to_string())
}
