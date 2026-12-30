//! # Parity::Parity::Oracle::Execution::Execution_Summary: Execution Summary
//!
//! ## Contract
//!
//! - Leaf `Execution_Summary` of `Parity::Parity::Oracle::Execution`; the
//!   parent router contract applies.

/// Reads an optional `<WaterDir>/OracleExecution.json` bounded-run receipt and
/// returns a deterministic summary with its digest, counts, status, runner and
/// sorted bounded cases.
///
/// # Errors
///
/// Returns a path-prefixed error when the report is unreadable, not UTF-8,
/// malformed JSON, missing a required typed field or has inconsistent counts.
pub fn Fn(Path:&Path) -> Result<Value, String> {

	if !Path.is_file() {
		return Ok(json!({
			"cases": [],
			"casesTotal": 0,
			"digest": null,
			"failed": 0,
			"files": 0,
			"passed": 0,
			"present": false,
			"runner": "not run",
			"skipped": 0,
			"status": "not run",
			"suites": 0,
			"tests": 0,
			"truncated": false
		}));
	}

	let Bytes = Hosted::File::Bytes::Fn(Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

	let Text = String::from_utf8(Bytes)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Report = Hosted::JSON::Parse::Fn(&Text)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Runner = Required_Text::Fn(&Report, "runner", Path)?;

	let Status = Required_Text::Fn(&Report, "status", Path)?;

	let Files = Required_Count::Fn(&Report, "files", Path)?;

	let Suites = Required_Count::Fn(&Report, "suites", Path)?;

	let Tests = Required_Count::Fn(&Report, "tests", Path)?;

	let Passed = Required_Count::Fn(&Report, "passed", Path)?;

	let Failed = Required_Count::Fn(&Report, "failed", Path)?;

	let Skipped = Required_Count::Fn(&Report, "skipped", Path)?;

	if Passed + Failed + Skipped != Tests {
		return Err(format!(
			"{}: passed+failed+skipped ({}) must equal tests ({Tests})",

			Path.display(),

			Passed + Failed + Skipped
		));
	}

	let Cases =
		Report.get("cases").and_then(Value::as_array).cloned().ok_or_else(
			|| format!("{}: missing array cases", Path.display()),
		)?;

	let mut Rows:Vec<Value> = Vec::with_capacity(Cases.len());

	for Case in Cases.iter() {
		let File = Required_Text::Fn(Case, "file", Path)?;

		let Suite = Required_Text::Fn(Case, "suite", Path)?;

		let Test = Required_Text::Fn(Case, "test", Path)?;

		Rows.push(json!({
			"file": File,
			"status": Required_Text::Fn(Case, "status", Path)?,
			"suite": Suite,
			"test": Test
		}));
	}

	Rows.sort_by_key(|Row| serde_json::to_string(Row).unwrap_or_default());

	let Rows_Total = Rows.len();

	let Truncated = Rows_Total > Cases::Const;

	Rows.truncate(Cases::Const);

	Ok(json!({
		"cases": Rows,
		"casesTotal": Rows_Total,
		"digest": Digest,
		"failed": Failed,
		"files": Files,
		"passed": Passed,
		"present": true,
		"runner": Runner,
		"skipped": Skipped,
		"status": Status,
		"suites": Suites,
		"tests": Tests,
		"truncated": Truncated
	}))
}

use std::path::Path;

use serde_json::{Value, json};

use super::{Required_Count, Required_Text};

use crate::Parity::Oracle::Contract::Cases;
