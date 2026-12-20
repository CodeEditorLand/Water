//! # Parity::Parity::Oracle: bounded VS Code test-suite oracle receipt
//!
//! ## Contract
//!
//! - `Fn(<Editor>, <WaterDir>) -> Result<Value, String>`: scans
//!   `<Editor>/src/vs/workbench/api/test/**` for VS Code test scenario metadata
//!   and corroboration rows in one parse per file (`Policy::Tests::Both`),
//!   digests every test source file, reads the optional
//!   `<WaterDir>/diagnostics.json` summary (`Typecheck::Summary`) and the
//!   optional `<WaterDir>/OracleExecution.json` bounded-run summary, then
//!   writes the deterministic document to `<WaterDir>/Oracle.json` and
//!   `<WaterDir>/receipts/Oracle.json`.
//! - `MUST` report `counts`, `sources`, `scenarios`, `corroboration`,
//!   `diagnostics`, `execution`, `policy`, `digests` (diagnostics, events,
//!   execution, parity and policy when present) and an explicit `gap`; the gap
//!   stays `feasible:false` until a bounded execution receipt is present, then
//!   records the executed counts/status and keeps the full-suite limitation.
//! - `MUST` encode the bounded Oracle policy in `policy`: the supported
//!   evidence is the bounded common mocha subset (`OracleExecution.json`), and
//!   the full VS Code suite requires the Editor install harness (documented
//!   command, prerequisites and acceptance criteria). A supplied receipt may
//!   claim `gap.fullSuite:true` only when its status is `full`, its executed
//!   files/suites/tests cover every parsed source/suite/test and `failed` is 0.
//! - `MUST` stay deterministic: sorted lists, relative paths and no timestamps.
//! - Refuses a missing Editor directory (`Editor_Missing`), unreadable or
//!   unparsable test files (via `Policy`), a malformed `diagnostics.json` (via
//!   `Typecheck::Summary`), a malformed `OracleExecution.json` and unwritable
//!   outputs (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Metadata-only unless `OracleExecution.json` is supplied; the oracle never
//!   invokes Node, mocha or electron itself and the full VS Code test suite
//!   remains open until the Editor harness prerequisites are met.
//! - Diagnostics are read from `<WaterDir>/diagnostics.json`; the oracle does
//!   not invoke the type checker.
//! - Only `src/vs/workbench/api/test/**` is scanned; the bounded supported
//!   subset is the `common/**` mocha files.

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use serde_json::{Value, json};

/// Receipt path relative to `WaterDir`.
pub const RECEIPT:&str = "receipts/Oracle.json";

/// Maximum execution case rows copied into the receipt.
const EXECUTION_CASES:usize = 64;

/// Supported Oracle policy mode.
const POLICY_MODE:&str = "bounded-mocha-subset";

/// Scope of the bounded supported mocha subset.
const SUBSET_SCOPE:&str = "src/vs/workbench/api/test/common/**";

/// Exact command for the full VS Code unit-test harness.
const FULL_SUITE_COMMAND:&str = "pnpm install && pnpm run compile && pnpm run electron && ./scripts/test.sh";

/// Prerequisites for a full-suite receipt.
const FULL_SUITE_PREREQUISITES:&[&str] = &[
	"Editor node_modules installed with pnpm (pnpm install)",

	"Editor compiled output (pnpm run compile)",

	"Electron unit-test harness downloaded (pnpm run electron)",

	"mocha and electron resolved from Editor node_modules",
];

/// Acceptance criteria before a supplied receipt may claim the full suite.
const FULL_SUITE_ACCEPTANCE:&[&str] = &[
	"OracleExecution.json status is full",

	"executed files, suites and tests equal Oracle.json counts files, suites and tests",

	"failed is 0 and passed + failed + skipped equals tests",

	"Oracle.json gap.fullSuite is true and gap.bounded is false",

	"Oracle.json and receipts/Oracle.json are byte-identical and Oracle tests plus Selfcheck pass",
];

/// Encodes the bounded Oracle policy in the receipt.
fn Policy() -> Value {

	json!({
		"fullSuite": {
			"acceptance": FULL_SUITE_ACCEPTANCE,
			"command": FULL_SUITE_COMMAND,
			"prerequisites": FULL_SUITE_PREREQUISITES,
			"supported": false,
		},
		"mode": POLICY_MODE,
		"subset": {
			"execution": "OracleExecution.json",
			"scope": SUBSET_SCOPE,
		},
		"supported": true,
	})
}

/// Runs the bounded test-suite oracle pass and writes `Oracle.json` plus the
/// receipt.
///
/// # Errors
///
/// Returns `Editor_Missing`, a path-prefixed test-file, diagnostics or
/// execution parse error, or an output write error.
pub fn Fn(Editor:&Path, WaterDir:&Path) -> Result<Value, String> {

	if !Editor.is_dir() {
		return Err(format!("Editor_Missing: {}", Editor.display()));
	}

	let (Scenarios, Corroboration) = ::Policy::Tests::Both(Editor)?;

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

	let ExecutionPath = WaterDir.join("OracleExecution.json");

	let Execution = Execution_Summary(&ExecutionPath)?;

	let Digests = json!({
		"diagnostics": Diagnostics.get("digest").cloned().unwrap_or(Value::Null),
		"events": Optional_Digest(&WaterDir.join("Harness").join("Events.json"))?,
		"execution": Execution.get("digest").cloned().unwrap_or(Value::Null),
		"parity": Optional_Digest(&WaterDir.join("Parity.json"))?,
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

	let Execution_Present =
		Execution.get("present").and_then(Value::as_bool).unwrap_or(false);

	let Executed_Files = Execution_Count(&Execution, "files");

	let Executed_Suites = Execution_Count(&Execution, "suites");

	let Executed_Tests = Execution_Count(&Execution, "tests");

	let Executed_Passed = Execution_Count(&Execution, "passed");

	let Executed_Failed = Execution_Count(&Execution, "failed");

	let Executed_Skipped = Execution_Count(&Execution, "skipped");

	let Execution_Status =
		Execution.get("status").and_then(Value::as_str).unwrap_or("not run");

	let Execution_Runner =
		Execution.get("runner").and_then(Value::as_str).unwrap_or("not run");

	let Full_Suite = Execution_Present
		&& Execution_Status == "full"
		&& Executed_Files as usize == Sources.len()

		&& Executed_Suites as usize == Suites
		&& Executed_Tests as usize == Tests
		&& Executed_Failed == 0;

	let Gap = if Full_Suite {
		json!({
			"bounded": false,
			"execution": format!(
				"full suite executed: {} files / {} suites / {} tests ({} passed, {} failed, {} skipped) of {} files / {} suites / {} tests",

				Executed_Files,

				Executed_Suites,

				Executed_Tests,

				Executed_Passed,

				Executed_Failed,

				Executed_Skipped,

				Sources.len(),

				Suites,

				Tests
			),
			"feasible": true,
			"fullSuite": true,
			"reason": format!(
				"Full VS Code test suite executed with the Editor harness ({}); bounded subset policy no longer limits the receipt.",

				Execution_Runner
			),
			"runner": Execution_Runner,
			"status": Execution_Status
		})
	} else if Execution_Present {
		let Incomplete_Full = Execution_Status == "full";

		json!({
			"bounded": true,
			"execution": format!(
				"bounded subset executed: {} files / {} suites / {} tests ({} passed, {} failed, {} skipped) of {} files / {} suites / {} tests; {} files not executed",

				Executed_Files,

				Executed_Suites,

				Executed_Tests,

				Executed_Passed,

				Executed_Failed,

				Executed_Skipped,

				Sources.len(),

				Suites,

				Tests,

				Sources.len().saturating_sub(Executed_Files as usize)
			),
			"feasible": true,
			"fullSuite": false,
			"reason": if Incomplete_Full {
				format!(
					"A receipt claimed status full but executed counts do not cover all parsed files/suites/tests or failed is non-zero ({}); treated as a bounded subset. Full VS Code test-suite execution requires Editor node_modules, pnpm and the mocha/electron harness.",

					Execution_Runner
				)
			} else {
				format!(
					"Bounded VS Code mocha subset ran with existing tooling ({}); full VS Code test-suite execution still requires Editor node_modules, pnpm and the mocha/electron harness.",

					Execution_Runner
				)
			},
			"runner": Execution_Runner,
			"status": Execution_Status
		})
	} else {
		json!({
			"bounded": false,
			"execution": "metadata-only: VS Code mocha suites are parsed, not executed",
			"feasible": false,
			"fullSuite": false,
			"reason": "The VS Code test harness requires pnpm, Node and the mocha/electron runner; this bounded oracle extracts suite/test metadata, corroboration spans and the diagnostics digest only.",
			"runner": "not run"
		})
	};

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
			"executedFailed": Executed_Failed,
			"executedFiles": Executed_Files,
			"executedPassed": Executed_Passed,
			"executedSkipped": Executed_Skipped,
			"executedSuites": Executed_Suites,
			"executedTests": Executed_Tests,
			"files": Sources.len(),
			"only": Only,
			"scenarios": Scenarios.len(),
			"skipped": Skipped,
			"suites": Suites,
			"tests": Tests
		},
		"diagnostics": Diagnostics,
		"digests": Digests,
		"execution": Execution,
		"gap": Gap,
		"policy": Policy(),
		"scenarios": Scenarios,
		"sources": Sources
	});

	Hosted::JSON::Write(&WaterDir.join("Oracle.json"), &Value)?;

	Hosted::JSON::Write(&WaterDir.join(RECEIPT), &Value)?;

	Ok(Value)
}

/// Reads a numeric field from an execution summary.
fn Execution_Count(Execution:&Value, Name:&str) -> u64 {

	Execution.get(Name).and_then(Value::as_u64).unwrap_or(0)
}

/// Reads an optional `<WaterDir>/OracleExecution.json` bounded-run receipt and
/// returns a deterministic summary with its digest, counts, status, runner and
/// sorted bounded cases.
///
/// # Errors
///
/// Returns a path-prefixed error when the report is unreadable, not UTF-8,
/// malformed JSON, missing a required typed field or has inconsistent counts.
pub fn Execution_Summary(Path:&Path) -> Result<Value, String> {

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

	let Bytes = Hosted::File::Bytes(Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Digest = Hosted::Digest::Bytes_Fn(&Bytes);

	let Text = String::from_utf8(Bytes)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Report = Hosted::JSON::Parse(&Text)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Runner = Required_Text(&Report, "runner", Path)?;

	let Status = Required_Text(&Report, "status", Path)?;

	let Files = Required_Count(&Report, "files", Path)?;

	let Suites = Required_Count(&Report, "suites", Path)?;

	let Tests = Required_Count(&Report, "tests", Path)?;

	let Passed = Required_Count(&Report, "passed", Path)?;

	let Failed = Required_Count(&Report, "failed", Path)?;

	let Skipped = Required_Count(&Report, "skipped", Path)?;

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
		let File = Required_Text(Case, "file", Path)?;

		let Suite = Required_Text(Case, "suite", Path)?;

		let Test = Required_Text(Case, "test", Path)?;

		let Case_Status = Required_Text(Case, "status", Path)?;

		Rows.push(json!({
			"file": File,
			"status": Case_Status,
			"suite": Suite,
			"test": Test
		}));
	}

	Rows.sort_by_key(|Row| serde_json::to_string(Row).unwrap_or_default());

	let Rows_Total = Rows.len();

	let Truncated = Rows_Total > EXECUTION_CASES;

	Rows.truncate(EXECUTION_CASES);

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

/// Reads a required non-empty string field from an execution receipt.
fn Required_Text(
	Value:&Value,

	Name:&str,

	Path:&Path,
) -> Result<String, String> {

	Value
		.get(Name)
		.and_then(Value::as_str)
		.filter(|Text| !Text.is_empty())
		.map(str::to_string)
		.ok_or_else(|| format!("{}: missing string {Name}", Path.display()))
}

/// Reads a required unsigned numeric field from an execution receipt.
fn Required_Count(Value:&Value, Name:&str, Path:&Path) -> Result<u64, String> {

	Value
		.get(Name)
		.and_then(Value::as_u64)
		.ok_or_else(|| format!("{}: missing number {Name}", Path.display()))
}

/// Digest of `Path` when it is a file, else `null`.
fn Optional_Digest(Path:&Path) -> Result<Value, String> {

	if Path.is_file() {
		return Ok(json!(Hosted::Digest::File(Path)?));
	}

	Ok(Value::Null)
}
