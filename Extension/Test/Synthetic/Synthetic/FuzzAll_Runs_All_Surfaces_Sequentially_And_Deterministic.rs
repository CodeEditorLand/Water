//! # LibraryExtension::Test::Synthetic::Synthetic::FuzzAll_Runs_All_Surfaces_Sequentially_And_Deterministic: FuzzAll_Runs_All_Surfaces_Sequentially_And_Deterministic
//!
//! ## Contract
//!
//! - Leaf `Synthetic::FuzzAll_Runs_All_Surfaces_Sequentially_And_Deterministic`
//!   of `LibraryExtension::Test::Synthetic`; the parent router contract
//!   applies.

#[test]
fn Fn() {

	let Text = Compiled::Text;

	// Activation selects every safe dictionary surface, not a fixed 48 subset.
	assert!(!Text.contains("FuzzAll(48"));

	assert!(Text.contains("FuzzAll(0, \"\")"));

	// Deterministic execution: surfaces run sequentially in selection order
	// and settle without wall-clock timeouts, deadlines or concurrency.
	assert!(!Text.contains("FuzzConcurrency"));

	assert!(!Text.contains("FuzzTimeoutMS"));

	assert!(!Text.contains("FuzzTotalCapMS"));

	assert!(!Text.contains("MockTimeoutMS"));

	assert!(!Text.contains("SandboxTimeoutMS"));

	assert!(!Text.contains("setTimeout"));

	assert!(!Text.contains("Promise.race"));

	assert!(!Text.contains("Date.now() >= Deadline"));

	assert!(Text.contains("for (const Surface of Selected)"));

	assert!(Text.contains("await RunSurface(Surface, Native)"));

	assert!(Text.contains("deferred: 0"));

	assert!(Text.contains("deferred: Summary.deferred"));

	assert!(Text.contains("skipped: Summary.skipped"));

	// Skip surfaces are loaded from generated FuzzSkip.json, not hardcoded.
	for Surface in [
		"VSCodeAPI/env/openExternal",

		"VSCodeAPI/window/showInputBox",

		"VSCodeAPI/window/showOpenDialog",

		"VSCodeAPI/window/showQuickPick",

		"VSCodeAPI/window/showSaveDialog",

		"VSCodeAPI/window/showWorkspaceFolderPick",

		"VSCodeAPI/workspace/applyEdit",
	] {
		assert!(
			!Text.contains(&format!("\"{Surface}\"")),

			"hardcoded skip surface {Surface} remains in compiled extension"
		);
	}

	assert!(!Text.contains("const FuzzSkip: string[] = ["));

	assert!(Text.contains("FuzzSkip.json"));

	assert!(Text.contains("__WaterFuzzSkip"));

	assert!(Text.contains("FuzzSkipReasons"));

	assert!(Text.contains("function FuzzSkipReason("));

	// executeCommand is kept but guarded to a safe probe command.
	assert!(Text.contains("Surface === \"VSCodeAPI/commands/executeCommand\""));

	assert!(Text.contains("Args.push(\"waterProbe.find\")"));

	// Deterministic selection: dedupe, skip filter, stable score tie-break,
	// and Limit <= 0 meaning all safe surfaces.
	assert!(Text.contains("function IsFuzzSkipped("));

	assert!(Text.contains("function UniqueSurfaces("));

	assert!(Text.contains("function SelectSurfaces("));

	assert!(Text.contains("B.Score - A.Score || A.Index - B.Index"));

	assert!(Text.contains("Limit > 0 ? Safe.slice(0, Limit) : Safe"));
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use LibraryExtension::{Build, Extension as Compiled, Synthetic};

use Schema::Schema::Shape::Model::Struct as Model;
