//! # Parity::Parity::Oracle::Fn: Fn
//!
//! ## Contract
//!
//! - Leaf `Fn` of `Parity::Parity::Oracle`; the parent router contract applies.

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};

use super::Contract::Receipt;
use super::Execution::{Execution_Count, Execution_Summary, Optional_Digest};
use super::Policy;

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

	let (Scenarios, Corroboration) = ::Policy::Tests::Both::Fn(Editor)?;

	let Files = ::Policy::Test_Source::Files::Fn(Editor);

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
		let Bytes = Hosted::File::Bytes::Fn(Path)
			.map_err(|Error| format!("{}: {Error}", Path.display()))?;

		let Relative = ::Policy::Test_Source::Relative::Fn(Editor, Path);

		let (Suites, Tests, Skipped) =
			Per_File.get(&Relative).copied().unwrap_or_default();

		Sources.push(json!({
			"bytes": Bytes.len(),
			"digest": Hosted::Digest::Bytes::Fn(&Bytes),
			"file": Relative,
			"skipped": Skipped,
			"suites": Suites,
			"tests": Tests
		}));
	}

	let DiagnosticsPath = WaterDir.join("diagnostics.json");

	let Diagnostics = ::Typecheck::Typecheck::Summary::Fn(&DiagnosticsPath)?;

	let ExecutionPath = WaterDir.join("OracleExecution.json");

	let Execution = Execution_Summary::Fn(&ExecutionPath)?;

	let Digests = json!({
		"diagnostics": Diagnostics.get("digest").cloned().unwrap_or(Value::Null),
		"events": Optional_Digest::Fn(&WaterDir.join("Harness").join("Events.json"))?,
		"execution": Execution.get("digest").cloned().unwrap_or(Value::Null),
		"parity": Optional_Digest::Fn(&WaterDir.join("Parity.json"))?,
		"policy": Optional_Digest::Fn(&WaterDir.join("Policy.json"))?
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

	let Executed_Files = Execution_Count::Fn(&Execution, "files");

	let Executed_Suites = Execution_Count::Fn(&Execution, "suites");

	let Executed_Tests = Execution_Count::Fn(&Execution, "tests");

	let Executed_Passed = Execution_Count::Fn(&Execution, "passed");

	let Executed_Failed = Execution_Count::Fn(&Execution, "failed");

	let Executed_Skipped = Execution_Count::Fn(&Execution, "skipped");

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
			"reason": if Execution_Status == "full" {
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
		"policy": Policy::Fn(),
		"scenarios": Scenarios,
		"sources": Sources
	});

	Hosted::JSON::Write::Fn(&WaterDir.join("Oracle.json"), &Value)?;

	Hosted::JSON::Write::Fn(&WaterDir.join(Receipt::Const), &Value)?;

	Ok(Value)
}
