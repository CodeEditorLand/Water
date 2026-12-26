//! # Typecheck::Typecheck::Summary: deterministic diagnostics summary
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<Value, String>`: reads an existing
//!   `diagnostics.json` report and returns a deterministic summary with
//!   `present`, `digest`, `count`, `ok`, `status`, `rowsTotal`, `truncated` and
//!   the first `SUMMARY_ROWS::Const` diagnostics sorted canonically; an absent
//!   file returns `present:false` with a null digest.
//!
//! ## Limits
//!
//! - Bounded to `SUMMARY_ROWS::Const` rows; `rowsTotal` carries the full count.

/// Reads an existing `diagnostics.json` report and returns a deterministic
/// summary with its digest, counts, status and bounded sorted rows.
///
/// # Errors
///
/// Returns a path-prefixed error when the report is unreadable, not UTF-8 or
/// malformed JSON.
pub fn Fn(Path:&Path) -> Result<serde_json::Value, String> {

	if !Path.is_file() {
		return Ok(serde_json::json!({
			"count": 0,
			"digest": null,
			"ok": false,
			"present": false,
			"rows": [],
			"rowsTotal": 0,
			"status": "absent",
			"truncated": false
		}));
	}

	let Bytes = Hosted::File::Bytes::Fn(Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

	let Text = String::from_utf8(Bytes)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Report = JSON::Parse::Fn(&Text)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let mut Rows:Vec<serde_json::Value> = Report
		.get("diagnostics")
		.and_then(|Item| Item.as_array())
		.cloned()
		.unwrap_or_default();

	Rows.sort_by_key(|Row| serde_json::to_string(Row).unwrap_or_default());

	let Rows_Total = Rows.len();

	let Truncated = Rows_Total > SUMMARY_ROWS::Const;

	Rows.truncate(SUMMARY_ROWS::Const);

	let Status = Report
		.get("status")
		.and_then(|Item| Item.as_str())
		.unwrap_or("Unknown")
		.to_string();

	Ok(serde_json::json!({
		"count": Report
		.get("count")
		.and_then(|Item| Item.as_u64())
		.unwrap_or(Rows_Total as u64),
		"digest": Digest,
		"ok": Report.get("ok").and_then(|Item| Item.as_bool()).unwrap_or(false),
		"present": true,
		"rows": Rows,
		"rowsTotal": Rows_Total,
		"status": Status,
		"truncated": Truncated
	}))
}

use std::path::Path;

use Hosted::JSON;

use super::SUMMARY_ROWS;
