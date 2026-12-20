//! # Parity::Parity::Oracle: bounded VS Code test-suite oracle receipt
//!
//! ## Contract
//!
//! - `Fn(<Editor>, <WaterDir>) -> Result<Value, String>`: scans
//!   `<Editor>/src/vs/workbench/api/test/**` for VS Code test scenario metadata
//!   (`Policy::Scenario`), collects corroboration rows (`Policy::Corroborate`),
//!   digests every test source file and reads the optional
//!   `<WaterDir>/diagnostics.json` summary (`Typecheck::Summary`), then writes
//!   the deterministic document to `<WaterDir>/Oracle.json` and
//!   `<WaterDir>/receipts/Oracle.json`.
//! - `MUST` report `counts`, `sources`, `scenarios`, `corroboration`,
//!   `diagnostics`, `digests` (diagnostics, policy and events when present) and
//!   an explicit `gap` with `feasible:false` because the VS Code mocha suite is
//!   not executed.
//! - `MUST` stay deterministic: sorted lists, relative paths and no timestamps.
//! - Refuses a missing Editor directory (`Editor_Missing`), unreadable or
//!   unparsable test files (via `Policy`), a malformed `diagnostics.json` (via
//!   `Typecheck::Summary`) and unwritable outputs (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Metadata-only oracle: it parses test files, never runs them; full VS Code
//!   test execution remains open.
//! - Diagnostics are read from `<WaterDir>/diagnostics.json`; the oracle does
//!   not invoke the type checker.
//! - Only `src/vs/workbench/api/test/**` is scanned.

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};

/// Receipt path relative to `WaterDir`.
pub const RECEIPT:&str = "receipts/Oracle.json";

/// Runs the bounded test-suite oracle pass and writes `Oracle.json` plus the
/// receipt.
///
/// # Errors
///
/// Returns `Editor_Missing`, a path-prefixed test-file or diagnostics parse
/// error, or an output write error.
pub fn Fn(Editor:&Path, WaterDir:&Path) -> Result<Value, String> {
	if !Editor.is_dir() {
		return Err(format!("Editor_Missing: {}", Editor.display()));
	}

	let Scenarios = ::Policy::Scenario::Fn(Editor)?;

	let Corroboration = ::Policy::Corroborate::Fn(Editor)?;

	let Files = ::Policy::Test_Source::Files(Editor);

	let mut Per_File:BBTreeMap<String, (usize, usize, usize)> =
		BBTreeMap::new();

	for Row in Scenarios.iter() {
		let Entry = Per_File.entry(Row.File.clone()).or_default();

		if Row.Kind == "suite" {
			Entry.0 += 1;
		} else {
			Entry.1 += 1;
		}

		if Row.Skip {
			Entry.2 += 1;
		}
	}

	let mut Sources:Vec<Value> = Vec::with_capacity(Files.len());

	for Path in Files.iter() {
		let Bytes = Hosted::File::Bytes(Path)
			.map_err(|Error| format!("{}: {Error}", Path.display()))?;

		let Relative = ::Policy::Test_Source::Relative(Editor, Path);

		let (Suites, Tests, Skipped) =
			Per_File.get(&Relative).copied().unwrap_or_default();

		Sources.push(json!({
			"bytes": Bytes.len(),
			"digest": Hosted::Digest::Bytes_Fn(&Bytes),
			"file": Relative,
			"skipped": Skipped,
			"suites": Suites,
			"tests": Tests
		}));
	}

	let DiagnosticsPath = WaterDir.join("diagnostics.json");

	let Diagnostics = ::Typecheck::Typecheck::Summary(&DiagnosticsPath)?;

	let Digests = json!({
		"diagnostics": Diagnostics.get("digest").cloned().unwrap_or(Value::Null),
		"events": Optional_Digest(&WaterDir.join("Harness").join("Events.json"))?,
		"policy": Optional_Digest(&WaterDir.join("Policy.json"))?
	});

	let Suites = Scenarios.iter().filter(|Row| Row.Kind == "suite").count();

	let Tests = Scenarios.iter().filter(|Row| Row.Kind == "test").count();

	let Skipped = Scenarios.iter().filter(|Row| Row.Skip).count();

	let Only = Scenarios.iter().filter(|Row| Row.Only).count();

	let Interactive =
		Corroboration.iter().filter(|Row| Row.Kind == "Interactive").count();

	let Mock = Corroboration.iter().filter(|Row| Row.Kind == "Mock").count();

	let Corroboration_Skip =
		Corroboration.iter().filter(|Row| Row.Kind == "Skip").count();

	let Gap = json!({
		"execution": "metadata-only: VS Code mocha suites are parsed, not executed",
		"feasible": false,
		"reason": "The VS Code test harness requires pnpm, Node and the mocha/electron runner; this bounded oracle extracts suite/test metadata, corroboration spans and the diagnostics digest only.",
		"runner": "not run"
	});

	let Value = json!({
		"corroboration": Corroboration,
		"counts": {
			"corroboration": Corroboration.len(),
			"corroborationInteractive": Interactive,
			"corroborationMock": Mock,
			"corroborationSkip": Corroboration_Skip,
			"diagnostics": Diagnostics.get("count").cloned().unwrap_or(json!(0)),
			"diagnosticsPresent": Diagnostics
				.get("present")
				.and_then(Value::as_bool)
				.map(usize::from)
				.unwrap_or(0),
			"diagnosticsRows": Diagnostics.get("rowsTotal").cloned().unwrap_or(json!(0)),
			"files": Sources.len(),
			"only": Only,
			"scenarios": Scenarios.len(),
			"skipped": Skipped,
			"suites": Suites,
			"tests": Tests
		},
		"diagnostics": Diagnostics,
		"digests": Digests,
		"gap": Gap,
		"scenarios": Scenarios,
		"sources": Sources
	});

	Hosted::JSON::Write(&WaterDir.join("Oracle.json"), &Value)?;

	Hosted::JSON::Write(&WaterDir.join(RECEIPT), &Value)?;

	Ok(Value)
}

/// Digest of `Path` when it is a file, else `null`.
fn Optional_Digest(Path:&Path) -> Result<Value, String> {
	if Path.is_file() {
		return Ok(json!(Hosted::Digest::File(Path)?));
	}

	Ok(Value::Null)
}
