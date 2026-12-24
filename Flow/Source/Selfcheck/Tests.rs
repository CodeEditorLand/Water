//! # Flow::Selfcheck::Tests: Tests
//!
//! ## Contract
//!
//! - Leaf `Tests` of `Flow::Selfcheck`; the parent router contract applies.

pub(in crate::Selfcheck) fn Fn() -> Result<String, String> {
	let Manifest = Path::new(env!("CARGO_MANIFEST_DIR"));

	if std::env::var_os("WATER_SELFCHECK_TESTS").is_some()
		|| std::env::var_os("CARGO_MANIFEST_DIR")
			.map(|Dir| Path::new(&Dir) == Manifest)
			.unwrap_or(false)
	{
		return Ok("skipped: nested selfcheck".to_string());
	}

	let Workspace = Canonical(&Manifest.join("..").join("..").join(".."));

	let Metadata = std::process::Command::new("cargo")
		.args(["metadata", "--no-deps", "--format-version", "1"])
		.current_dir(&Workspace)
		.output()
		.map_err(|Error| format!("tests metadata spawn failed: {Error}"))?;

	if !Metadata.status.success() {
		return Err(format!(
			"tests metadata failed: {}",
			Tail(&String::from_utf8_lossy(&Metadata.stderr))
		));
	}

	let Parsed:Value = serde_json::from_slice(&Metadata.stdout)
		.map_err(|Error| format!("tests metadata parse failed: {Error}"))?;

	let WaterRoot = Canonical(&Workspace.join("Element").join("Water"));

	let mut Crates:Vec<String> = Parsed
		.get("packages")
		.and_then(Value::as_array)
		.into_iter()
		.flatten()
		.filter(|Package| {
			Package
				.get("manifest_path")
				.and_then(Value::as_str)
				.map(|Path_Text| Path::new(Path_Text).starts_with(&WaterRoot))
				.unwrap_or(false)
		})
		.filter_map(|Package| {
			Package.get("name").and_then(Value::as_str).map(String::from)
		})
		.collect();

	Crates.sort();

	if Crates.is_empty() {
		return Err("tests refused: no Water crates in workspace".to_string());
	}

	let mut Command = std::process::Command::new("cargo");

	Command.arg("test").arg("--no-fail-fast");

	for Crate in &Crates {
		Command.arg("-p").arg(Crate);
	}

	let Output = Command
		.current_dir(&Workspace)
		.env("WATER_SELFCHECK_TESTS", "1")
		.output()
		.map_err(|Error| format!("tests spawn failed: {Error}"))?;

	let Stdout = String::from_utf8_lossy(&Output.stdout);

	let Stderr = String::from_utf8_lossy(&Output.stderr);

	let (Passed, Failed, Suites) = Counts(&Stdout);

	let Detail =
		format!("{Passed} passed, {Failed} failed across {Suites} suite(s)");

	if Failed > 0 || !Output.status.success() {
		if Failed > 0 {
			return Err(Detail);
		}

		return Err(format!("tests failed to run: {}", Tail(&Stderr)));
	}

	Ok(Detail)
}

use std::{
	path::{Path, PathBuf},
	sync::atomic::{AtomicUsize, Ordering},
};
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Value, json};
use crate::Selfcheck::Counter::Const as Counter;
use crate::Selfcheck::Gates::Naming::Fn as Naming;
use crate::Selfcheck::Gates::Fixture_Round_Trip::Fn as Fixture_Round_Trip;
use crate::Selfcheck::Gates::Fixture_Determinism::Fn as Fixture_Determinism;
use crate::Selfcheck::Support::Counts::Fn as Counts;
use crate::Selfcheck::Support::Tail::Fn as Tail;
use crate::Selfcheck::Support::Canonical::Fn as Canonical;
use crate::Selfcheck::Support::Scratch_Dir::Fn as Scratch_Dir;
use crate::Selfcheck::Support::Check::Fn as Check;
use crate::Selfcheck::Support::Determinism::Fn as Determinism;
