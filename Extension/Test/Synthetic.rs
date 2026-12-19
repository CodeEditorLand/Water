//! # Extension::Test::Synthetic: schema-driven generation contract
//!
//! ## What this is
//!
//! Verifies that the synthetic extension generator emits exactly the VS Code
//! `languages.register*Provider` method names present in the parsed schema (no
//! invented or near-duplicate names) into both `package.json` contributes and
//! `extension.js` call sites, while preserving the existing `waterProbe.fuzz` /
//! `waterProbe.ui` driver and the Rest-compiled build path. It also pins the
//! fuzzer's activation contract: all safe dictionary surfaces, bounded
//! concurrency/timeout/total cap, exact skip list, guarded `executeCommand`,
//! deterministic selection, and exact `Port`/`Flow`/error recording.
//!
//! ## What it refuses
//!
//! - Any generated identifier absent from the schema: the test fails.
//! - Missing base commands or broken Rest-only build: the test fails.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use Extension::{Build, Extension as Compiled, Synthetic};
use WaterSchema::Schema::Model;

fn Repo() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn Real_Features() -> PathBuf {
	Repo().join(
		"Dependency/Microsoft/Dependency/Editor/src/vs/editor/common/services/\
		 languageFeatures.ts",
	)
}

fn Real_ExtHost() -> PathBuf {
	Repo().join(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/\
		 extHost.api.impl.ts",
	)
}

fn Fixture_Features() -> PathBuf {
	Repo().join("Element/Water/Schema/Test/Fixtures/languageFeatures.ts")
}

fn Fixture_ExtHost() -> PathBuf {
	Repo().join("Element/Water/Schema/Test/Fixtures/extHost.api.impl.ts")
}

fn Real_Or_Fixture_Model() -> Model {
	let Features = Real_Features();
	let ExtHost = Real_ExtHost();

	if Features.is_file() && ExtHost.is_file() {
		return WaterSchema::Schema::Parse::Fn(&Features, &ExtHost)
			.expect("real VS Code schema parses");
	}

	WaterSchema::Schema::Parse::Fn(&Fixture_Features(), &Fixture_ExtHost())
		.expect("fixture schema parses")
}

fn Fixture_Model() -> Model {
	WaterSchema::Schema::Parse::Fn(&Fixture_Features(), &Fixture_ExtHost())
		.expect("fixture schema parses")
}

fn Expected_Methods(Model:&Model) -> Vec<String> {
	Model
		.Methods
		.iter()
		.filter(|Method| {
			Method.Namespace == "languages"
				&& Method.Name.starts_with("register")
				&& Method.Name.ends_with("Provider")
		})
		.map(|Method| Method.Name.clone())
		.collect()
}

fn Write_Dictionary(Dir:&Path) -> PathBuf {
	let Path = Dir.join("dictionary.json");

	std::fs::write(&Path, "{\"surfaces\":[]}\n").expect("write dictionary");

	Path
}

/// Extracts every `register...Provider` identifier token from text.
fn Register_Provider_Tokens(Text:&str) -> BTreeSet<String> {
	let mut Out:BTreeSet<String> = BTreeSet::new();

	let mut Current = String::new();

	for Character in Text.chars() {
		if Character.is_ascii_alphanumeric() || Character == '_' {
			Current.push(Character);
		} else {
			if Current.starts_with("register") && Current.ends_with("Provider") {
				Out.insert(Current.clone());
			}

			Current.clear();
		}
	}

	if Current.starts_with("register") && Current.ends_with("Provider") {
		Out.insert(Current);
	}

	Out
}

/// Parses generated `extension.js` as CommonJS to prove it is valid JavaScript.
fn Assert_Js_Parses(Text:&str) {
	let Allocator = oxc_allocator::Allocator::default();

	let Parsed =
		oxc_parser::Parser::new(&Allocator, Text, oxc_span::SourceType::cjs())
			.parse();

	let Errors:Vec<String> =
		Parsed.diagnostics.iter().map(|Each| Each.to_string()).collect();

	assert!(
		Errors.is_empty(),
		"generated extension.js is not valid JavaScript: {}",
		Errors.join("; ")
	);
}

fn Package_Commands(Package:&serde_json::Value) -> BTreeSet<String> {
	Package["contributes"]["commands"]
		.as_array()
		.expect("contributes.commands array")
		.iter()
		.filter_map(|Each| Each["command"].as_str())
		.map(str::to_string)
		.collect()
}

#[test]
fn Generates_Exact_Method_Names_From_Schema() {
	let Model = Real_Or_Fixture_Model();

	let Expected = Expected_Methods(&Model);

	assert!(!Expected.is_empty(), "schema has languages methods");

	let Dir = tempfile::tempdir().expect("temp dir");

	let Dictionary = Write_Dictionary(Dir.path());

	let Out = Dir.path().join("out");

	let Count = Synthetic::Fn(&Model, &Dictionary, &Out)
		.expect("synthetic package writes");

	assert_eq!(Count, Expected.len());

	let Extension_Text =
		std::fs::read_to_string(Out.join("extension.js")).expect("read extension.js");

	Assert_Js_Parses(&Extension_Text);

	let Package_Text =
		std::fs::read_to_string(Out.join("package.json")).expect("read package.json");

	let Package:serde_json::Value =
		serde_json::from_str(&Package_Text).expect("package.json is valid JSON");

	// Base driver preserved.
	assert!(Extension_Text.contains("waterProbe.fuzz"));
	assert!(Extension_Text.contains("waterProbe.ui"));
	assert!(Extension_Text.contains("__WaterNative.record"));

	// The recorded Port is the exact schema surface, not a synthetic label;
	// ok/fail is carried in the flow field (and error flag).
	assert!(!Extension_Text.contains("Extension/Synthetic/"));
	assert!(Extension_Text.contains(
		"globalThis.__WaterNative.record(\n				Surface,\n				Surface.length,"
	));
	assert!(Extension_Text.contains(
		"\"synthetic/\" + (Ok ? \"ok\" : \"fail\")"
	));

	assert_eq!(Package["activationEvents"], serde_json::json!(["*"]));

	assert!(
		Package["contributes"]["languages"]
			.as_array()
			.is_some_and(|Each| !Each.is_empty()),
		"contributes.languages generated"
	);

	let Commands = Package_Commands(&Package);

	for Base in ["waterProbe.fuzz", "waterProbe.find", "waterProbe.ui"] {
		assert!(Commands.contains(Base), "missing base command {Base}");
	}

	for Name in &Expected {
		let Command = format!("waterProbe.call.{Name}");

		assert!(
			Commands.contains(&Command),
			"package.json missing schema command {Command}"
		);

		assert!(
			Extension_Text.contains(&format!("VSCode.languages.{Name}(")),
			"extension.js missing exact schema call {Name}"
		);

		assert!(
			Extension_Text.contains(&format!("\"VSCodeAPI/languages/{Name}\"")),
			"extension.js missing exact schema surface VSCodeAPI/languages/{Name}"
		);

		assert!(
			Extension_Text.contains(&format!("\"{Command}\"")),
			"extension.js missing command registration for {Command}"
		);
	}

	// No extra or invented schema-derived commands.
	let Call_Commands:BTreeSet<String> = Commands
		.iter()
		.filter(|Each| Each.starts_with("waterProbe.call."))
		.map(|Each| Each.trim_start_matches("waterProbe.call.").to_string())
		.collect();

	let Expected_Set:BTreeSet<String> = Expected.iter().cloned().collect();

	assert_eq!(Call_Commands, Expected_Set);

	// Every `register...Provider` token emitted in either artifact is a schema
	// method name (no invented or near-duplicate names).
	let Expected_Set:BTreeSet<String> = Expected.iter().cloned().collect();

	let Extension_Tokens = Register_Provider_Tokens(&Extension_Text);

	assert_eq!(
		Extension_Tokens, Expected_Set,
		"extension.js emitted non-schema register*Provider names"
	);

	let Package_Tokens = Register_Provider_Tokens(&Package_Text);

	assert_eq!(
		Package_Tokens, Expected_Set,
		"package.json emitted non-schema register*Provider names"
	);

	// Type-derived samples: provider objects with resolved methods and
	// Uri/Position helpers.
	assert!(Extension_Text.contains("function __WaterSyntheticProvider("));
	assert!(Extension_Text.contains("Promise.resolve(Value)"));
	assert!(Extension_Text.contains("function __WaterSyntheticUri("));
	assert!(Extension_Text.contains("function __WaterSyntheticPosition("));
	assert!(Extension_Text.contains("provideHover"));
}

#[test]
fn Fixture_Schema_Drives_Generated_Output() {
	let Model = Fixture_Model();

	let Expected = Expected_Methods(&Model);

	assert_eq!(
		Expected,
		vec![
			"registerCodeActionsProvider",
			"registerDocumentPasteEditProvider",
			"registerInlineCompletionItemProvider",
			"registerDocumentDropEditProvider"
		]
	);

	let Dir = tempfile::tempdir().expect("temp dir");

	let Dictionary = Write_Dictionary(Dir.path());

	let Out = Dir.path().join("out");

	let Count = Synthetic::Fn(&Model, &Dictionary, &Out)
		.expect("fixture synthetic package writes");

	assert_eq!(Count, 4);

	let Extension_Text =
		std::fs::read_to_string(Out.join("extension.js")).expect("read extension.js");

	Assert_Js_Parses(&Extension_Text);

	let Package_Text =
		std::fs::read_to_string(Out.join("package.json")).expect("read package.json");

	assert!(Extension_Text.contains(
		"VSCode.languages.registerCodeActionsProvider(\"*\", \
		 __WaterSyntheticProvider(\"vscode.CodeActionProvider\")"
	));

	assert!(Extension_Text.contains(
		"VSCode.languages.registerDocumentPasteEditProvider(\"*\", \
		 __WaterSyntheticProvider(\"vscode.DocumentPasteEditProvider\")"
	));

	assert!(Extension_Text.contains(
		"VSCode.languages.registerInlineCompletionItemProvider(\"*\", \
		 __WaterSyntheticProvider(\"vscode.InlineCompletionItemProvider\")"
	));

	assert!(Extension_Text.contains(
		"VSCode.languages.registerDocumentDropEditProvider(\"*\", \
		 __WaterSyntheticProvider(\"vscode.DocumentDropEditProvider\")"
	));

	// Near-duplicate names absent from the fixture must not be invented.
	for Absent in [
		"registerCodeActionProvider",
		"registerInlineCompletionsProvider",
		"registerDocumentOnDropEditProvider",
		"registerHoverProvider",
	] {
		assert!(
			!Register_Provider_Tokens(&Extension_Text).contains(Absent),
			"extension.js invented {Absent}"
		);

		assert!(
			!Register_Provider_Tokens(&Package_Text).contains(Absent),
			"package.json invented {Absent}"
		);
	}

	let Package:serde_json::Value =
		serde_json::from_str(&Package_Text).expect("package.json is valid JSON");

	let Commands = Package_Commands(&Package);

	for Name in &Expected {
		assert!(Commands.contains(&format!("waterProbe.call.{Name}")));
	}
}

#[test]
fn Build_Synthetic_Reads_Schema_Json() {
	let Model = Fixture_Model();

	let Dir = tempfile::tempdir().expect("temp dir");

	let Schema = Dir.path().join("schema.json");

	WaterSchema::JSON::Write(&Schema, &Model).expect("write schema.json");

	let Dictionary = Write_Dictionary(Dir.path());

	let Out = Dir.path().join("out");

	let Count = Build::Synthetic::Fn(&Schema, &Dictionary, &Out)
		.expect("synthetic build reads schema.json");

	assert_eq!(Count, 4);

	assert!(Out.join("extension.js").is_file());
	assert!(Out.join("package.json").is_file());
	assert!(Out.join("dictionary.json").is_file());

	let Missing = Dir.path().join("missing.json");

	assert_eq!(
		Build::Synthetic::Fn(&Missing, &Dictionary, &Out),
		Err("Schema_Missing".to_string())
	);
}

#[test]
fn Rest_Compiled_Base_Build_Still_Works() {
	let Dir = tempfile::tempdir().expect("temp dir");

	let Dictionary = Write_Dictionary(Dir.path());

	let Out = Dir.path().join("out");

	Build::Fn(&Dictionary, &Out).expect("Rest-compiled base build writes");

	let Extension_Text =
		std::fs::read_to_string(Out.join("extension.js")).expect("read extension.js");

	assert_eq!(Extension_Text, Compiled::Text);

	assert!(!Compiled::Text.is_empty());

	assert!(Compiled::Text.contains("waterProbe.fuzz"));
	assert!(Compiled::Text.contains("waterProbe.ui"));

	// Fuzzer and UI record the exact VS Code surface as Port; ok/fail lives in
	// the flow field and error flag, with step/error detail in the stack.
	assert!(!Compiled::Text.contains("Extension/Fuzz/"));
	assert!(!Compiled::Text.contains("Extension/UI/"));
	assert!(Compiled::Text.contains("\"fuzz/\" + (Result.Ok ? \"ok\" : \"fail\")"));
	assert!(Compiled::Text.contains("\"ui/\" + (Ok ? \"ok\" : \"fail\")"));
	for Surface in [
		"VSCodeAPI/commands/executeCommand",
		"VSCodeAPI/workspace/openTextDocument",
		"VSCodeAPI/window/showTextDocument",
		"VSCodeAPI/window/activeTextEditor",
	] {
		assert!(
			Compiled::Text.contains(&format!("\"{Surface}\"")),
			"compiled extension missing exact surface {Surface}"
		);
	}

	let Package:serde_json::Value =
		serde_json::from_str(&std::fs::read_to_string(Out.join("package.json")).unwrap())
			.expect("package.json is valid JSON");

	let Commands = Package_Commands(&Package);

	assert!(Commands.contains("waterProbe.fuzz"));
	assert!(Commands.contains("waterProbe.find"));
	assert!(Commands.contains("waterProbe.ui"));

	assert!(
		Commands
			.iter()
			.all(|Each| !Each.starts_with("waterProbe.call.")),
		"base build has no schema-derived commands"
	);

	assert_eq!(
		std::fs::read_to_string(Out.join("dictionary.json")).unwrap(),
		"{\"surfaces\":[]}\n"
	);
}

#[test]
fn FuzzAll_Runs_All_Surfaces_Bounded_And_Deterministic() {
	let Text = Compiled::Text;

	// Activation selects every safe dictionary surface, not a fixed 48 subset.
	assert!(!Text.contains("FuzzAll(48"));
	assert!(Text.contains("FuzzAll(0, \"\")"));

	// Bounded execution: parallel workers, per-surface timeout, total cap.
	assert!(Text.contains("const FuzzConcurrency = 12;"));
	assert!(Text.contains("const FuzzTimeoutMS = 250;"));
	assert!(Text.contains("const FuzzTotalCapMS = 2e4;"));
	assert!(Text.contains("setTimeout(Resolve, FuzzTimeoutMS)"));
	assert!(Text.contains("Date.now() >= Deadline"));
	assert!(Text.contains("deferred: Summary.deferred"));
	assert!(Text.contains("skipped: Summary.skipped"));

	// Exact modal/blocking/irreversible surfaces in the skip list.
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
			Text.contains(&format!("\"{Surface}\"")),
			"skip list missing exact surface {Surface}"
		);
	}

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
