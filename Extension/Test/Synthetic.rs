//! # Extension::Test::Synthetic: schema-driven generation and policy contract
//!
//! ## Contract
//!
//! - Covers `Synthetic::Fn`, `Synthetic::With_Policy`, `Build::Synthetic::Fn`,
//!   `Build::Fn`, `Build::With_Policy` and `Build::Parse_Policy`: generated
//!   `package.json` commands and `extension.js` call sites carry exactly the
//!   schema's `languages.register*Provider` names, no invented or
//!   near-duplicate names.
//! - Covers the fuzzer activation contract in the compiled `Extension.ts`:
//!   strategy maps loaded from `FuzzSkip.json`, sequential execution in
//!   selection order without wall-clock timeouts, deadlines or concurrency,
//!   guarded `executeCommand`, deterministic selection and exact
//!   `Port`/`Flow`/error recording.
//! - Covers policy parsing: malformed JSON, missing `surfaces`, non-boolean
//!   `Skip`, missing `Surface` and unknown `Strategy` refuse with
//!   `Policy_Invalid:`; a policy without `Strategy` derives it from `Skip`.
//! - Covers `API.json` emission from the fixture schema and typed-argument
//!   synthesis through the `node` harness (`typed-args.cjs` +
//!   `vscode-stub.js`).
//! - `UI_Scenarios_Copy_From_Generated_Table` proves `Build::Copy_UI` and the
//!   base/synthetic builds copy `WaterDir/UI.json` to `Out/UIScenarios.json`
//!   and copy nothing when the source is absent.
//! - `MUST` fail when a generated identifier is absent from the schema, a base
//!   command is missing, the Rest-only build breaks, or a policy is not refused
//!   (mechanism: `assert!`/`assert_eq!`).
//!
//! ## Limits
//!
//! - Requires `node` on `PATH` for the typed-args test; it does not skip when
//!   `node` is absent.
//! - Only `Generates_Exact_Method_Names_From_Schema` prefers the real VS Code
//!   schema files; the other tests read the `Element/Water/Extension/Test/
//!   Fixtures` files.
//! - The fuzzer assertions match substrings of the compiled text, not runtime
//!   behaviour.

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

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use ::Extension::{Build, Extension as Compiled, Synthetic};
use ::Schema::Schema::Model;

/// Repository root above the crate (`../../..` from the manifest directory).
fn Repo() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..") }

/// Path to the real VS Code `languageFeatures.ts` source in the dependency
/// tree.
fn Real_Features() -> PathBuf {
	Repo().join(
		"Dependency/Microsoft/Dependency/Editor/src/vs/editor/common/services/\
		 languageFeatures.ts",
	)
}

/// Path to the real VS Code `extHost.api.impl.ts` source.
fn Real_ExtHost() -> PathBuf {
	Repo().join(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/\
		 extHost.api.impl.ts",
	)
}

/// Path to the fixture `languageFeatures.ts`.
fn Fixture_Features() -> PathBuf {
	Repo().join("Element/Water/Schema/Test/Fixtures/languageFeatures.ts")
}

/// Path to the fixture `vscode.d.ts`.
fn Fixture_VSCode_Dts() -> PathBuf {
	Repo().join("Element/Water/Schema/Test/Fixtures/vscode.d.ts")
}

/// Path to the fixture `extHost.api.impl.ts`.
fn Fixture_ExtHost() -> PathBuf {
	Repo().join("Element/Water/Schema/Test/Fixtures/extHost.api.impl.ts")
}

/// Parses the real VS Code sources when both exist, otherwise the fixtures.
fn Real_Or_Fixture_Model() -> Model {
	let Features = Real_Features();
	let ExtHost = Real_ExtHost();

	if Features.is_file() && ExtHost.is_file() {
		return ::Schema::Schema::Parse::Fn(&Features, &ExtHost)
			.expect("real VS Code schema parses");
	}

	::Schema::Schema::Parse::Fn(&Fixture_Features(), &Fixture_ExtHost())
		.expect("fixture schema parses")
}

/// Parses the fixture sources into a schema model.
fn Fixture_Model() -> Model {
	::Schema::Schema::Parse::Fn(&Fixture_Features(), &Fixture_ExtHost())
		.expect("fixture schema parses")
}

/// The `languages.register*Provider` method names of `Model`, in schema order.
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

/// Writes an empty-surface `Dictionary.json` into `Dir` and returns its path.
fn Write_Dictionary(Dir:&Path) -> PathBuf {
	let Path = Dir.join("Dictionary.json");

	std::fs::write(&Path, "{\"surfaces\":[]}\n").expect("write dictionary");

	Path
}

/// Path to the fixture `Policy.json`.
fn Fixture_Policy() -> PathBuf {
	Repo().join("Element/Water/Extension/Test/Fixtures/Policy.json")
}

/// Path to the fixture `Schema.json`.
fn Fixture_Schema() -> PathBuf {
	Repo().join("Element/Water/Extension/Test/Fixtures/Schema.json")
}

/// Path to the `vscode` stub module the typed-args harness imports.
fn Fixture_VSCode_Stub() -> PathBuf {
	Repo().join("Element/Water/Extension/Test/Fixtures/vscode-stub.js")
}

/// Path to the `node` harness that exercises generated typed arguments.
fn Fixture_Typed_Args_Harness() -> PathBuf {
	Repo().join("Element/Water/Extension/Test/Fixtures/typed-args.cjs")
}

/// Reads the fixture `Schema.json` into a schema model.
fn Fixture_Schema_Model() -> Model {
	let Value = Hosted::JSON::Read(&Fixture_Schema())
		.expect("read fixture Schema.json");

	serde_json::from_value(Value).expect("fixture schema model")
}

/// Installs the `vscode` stub into `Out/node_modules`, runs the typed-args
/// harness with `node` for `Surfaces`, and parses its JSON output.
fn Run_Typed_Args(Out:&Path, Surfaces:&[&str]) -> serde_json::Value {
	let Stub = Out.join("node_modules").join("vscode");

	std::fs::create_dir_all(&Stub).expect("create vscode stub dir");

	std::fs::copy(Fixture_VSCode_Stub(), Stub.join("index.js"))
		.expect("copy vscode stub");

	let Output = std::process::Command::new("node")
		.arg(Fixture_Typed_Args_Harness())
		.arg(Out.join("extension.js"))
		.args(Surfaces)
		.output()
		.expect("run typed-args node harness");

	assert!(
		Output.status.success(),
		"node typed-args harness failed: {}",
		String::from_utf8_lossy(&Output.stderr)
	);

	let Text = String::from_utf8_lossy(&Output.stdout);

	serde_json::from_str(Text.trim()).expect("typed args JSON")
}

/// Copies the fixture policy to `Dir/Policy.json` and returns its path.
fn Write_Policy(Dir:&Path) -> PathBuf {
	let Path = Dir.join("Policy.json");

	std::fs::copy(Fixture_Policy(), &Path).expect("copy policy fixture");

	Path
}

/// Reads and parses the generated `FuzzSkip.json` of `Out`.
fn Policy_JSON(Out:&Path) -> serde_json::Value {
	let Text = std::fs::read_to_string(Out.join("FuzzSkip.json"))
		.expect("read FuzzSkip.json");

	serde_json::from_str(&Text).expect("FuzzSkip.json is valid JSON")
}

/// `Surface` names of the `FuzzSkip` entries.
fn FuzzSkip_Surfaces(Value:&serde_json::Value) -> Vec<String> {
	Value["FuzzSkip"]
		.as_array()
		.expect("FuzzSkip array")
		.iter()
		.filter_map(|Each| Each["Surface"].as_str())
		.map(str::to_string)
		.collect()
}

/// `Fuzzable` surface names, which are plain strings.
fn Fuzzable_Surfaces(Value:&serde_json::Value) -> Vec<String> {
	Value["Fuzzable"]
		.as_array()
		.expect("Fuzzable array")
		.iter()
		.filter_map(|Each| Each.as_str())
		.map(str::to_string)
		.collect()
}

/// `Surface` names of the entries under `Key` (`Mock` or `Sandbox`).
fn Strategy_Entry_Surfaces(Value:&serde_json::Value, Key:&str) -> Vec<String> {
	Value[Key]
		.as_array()
		.unwrap_or_else(|| panic!("{Key} array"))
		.iter()
		.filter_map(|Each| Each["Surface"].as_str())
		.map(str::to_string)
		.collect()
}

/// Asserts a strategy entry carries all five string fields.
fn Assert_Entry_Fields(Entry:&serde_json::Value) {
	for Key in ["Surface", "Effect", "Strategy", "Reason", "Channel"] {
		assert!(
			Entry.get(Key).and_then(|Each| Each.as_str()).is_some(),
			"strategy entry missing string field {Key}: {Entry}"
		);
	}
}

/// Extracts every `register...Provider` identifier token from text.
fn Register_Provider_Tokens(Text:&str) -> BBTreeSet<String> {
	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	let mut Current = String::new();

	for Character in Text.chars() {
		if Character.is_ascii_alphanumeric() || Character == '_' {
			Current.push(Character);
		} else {
			if Current.starts_with("register") && Current.ends_with("Provider")
			{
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

/// The `contributes.commands` command names of a generated `package.json`.
fn Package_Commands(Package:&serde_json::Value) -> BBTreeSet<String> {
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

	Write_Policy(Dir.path());

	let Out = Dir.path().join("out");

	let Count = Synthetic::Fn(&Model, &Dictionary, &Out)
		.expect("synthetic package writes");

	assert_eq!(Count, Expected.len());

	let Extension_Text = std::fs::read_to_string(Out.join("extension.js"))
		.expect("read extension.js");

	Assert_Js_Parses(&Extension_Text);

	assert!(Out.join("FuzzSkip.json").is_file());

	let Package_Text = std::fs::read_to_string(Out.join("package.json"))
		.expect("read package.json");

	let Package:serde_json::Value = serde_json::from_str(&Package_Text)
		.expect("package.json is valid JSON");

	// Base driver preserved.
	assert!(Extension_Text.contains("waterProbe.fuzz"));
	assert!(Extension_Text.contains("waterProbe.ui"));
	assert!(Extension_Text.contains("__WaterNative.record"));

	// Fenced markdown notes are stripped to comment text, never leaking fences.
	assert!(
		Extension_Text.contains(
			"// Generated by Extension::Synthetic from Schema::Model facts."
		),
		"generated note missing from extension.js"
	);
	assert!(
		Extension_Text.contains(
			"// Schema-derived call sites: exact VS Code \
			 languages.register*Provider names."
		),
		"call-sites note missing from extension.js"
	);
	assert!(
		!Extension_Text.contains("```"),
		"markdown fence leaked into extension.js"
	);

	// The recorded Port is the exact schema surface, not a synthetic label;
	// ok/fail is carried in the flow field (and error flag).
	assert!(!Extension_Text.contains("Extension/Synthetic/"));
	assert!(Extension_Text.contains("globalThis.__WaterNative.record("));
	assert!(Extension_Text.contains("Surface.length,"));
	assert!(
		Extension_Text.contains("\"synthetic/\" + (Ok ? \"ok\" : \"fail\")")
	);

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
			"extension.js missing exact schema surface \
			 VSCodeAPI/languages/{Name}"
		);

		assert!(
			Extension_Text.contains(&format!("\"{Command}\"")),
			"extension.js missing command registration for {Command}"
		);
	}

	// No extra or invented schema-derived commands.
	let Call_Commands:BBTreeSet<String> = Commands
		.iter()
		.filter(|Each| Each.starts_with("waterProbe.call."))
		.map(|Each| Each.trim_start_matches("waterProbe.call.").to_string())
		.collect();

	let Expected_Set:BBTreeSet<String> = Expected.iter().cloned().collect();

	assert_eq!(Call_Commands, Expected_Set);

	// Every `register...Provider` token emitted in either artifact is a schema
	// method name (no invented or near-duplicate names).
	let Expected_Set:BBTreeSet<String> = Expected.iter().cloned().collect();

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

	Write_Policy(Dir.path());

	let Out = Dir.path().join("out");

	let Count = Synthetic::Fn(&Model, &Dictionary, &Out)
		.expect("fixture synthetic package writes");

	assert_eq!(Count, 4);

	let Extension_Text = std::fs::read_to_string(Out.join("extension.js"))
		.expect("read extension.js");

	Assert_Js_Parses(&Extension_Text);

	let FuzzSkip = Policy_JSON(&Out);

	assert_eq!(
		FuzzSkip_Surfaces(&FuzzSkip),

		vec!["VSCodeAPI/env/openExternal"]
	);

	assert_eq!(
		Fuzzable_Surfaces(&FuzzSkip),

		vec![
			"VSCodeAPI/commands/executeCommand",

			"VSCodeAPI/window/activeTextEditor"
		]
	);

	assert_eq!(
		Strategy_Entry_Surfaces(&FuzzSkip, "Mock"),

		vec![
			"VSCodeAPI/window/showInputBox",

			"VSCodeAPI/window/showOpenDialog",

			"VSCodeAPI/window/showQuickPick",

			"VSCodeAPI/window/showSaveDialog",

			"VSCodeAPI/window/showWorkspaceFolderPick"
		]
	);

	assert_eq!(
		Strategy_Entry_Surfaces(&FuzzSkip, "Sandbox"),

		vec!["VSCodeAPI/workspace/applyEdit"]
	);

	let Package_Text = std::fs::read_to_string(Out.join("package.json"))
		.expect("read package.json");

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

	let Package:serde_json::Value = serde_json::from_str(&Package_Text)
		.expect("package.json is valid JSON");

	let Commands = Package_Commands(&Package);

	for Name in &Expected {
		assert!(Commands.contains(&format!("waterProbe.call.{Name}")));
	}
}

#[test]
fn Build_Synthetic_Reads_Schema_JSON() {

	let Model = Fixture_Model();

	let Dir = tempfile::tempdir().expect("temp dir");

	let Schema = Dir.path().join("Schema.json");

	Hosted::JSON::Write(&Schema, &Model).expect("write Schema.json");

	let Dictionary = Write_Dictionary(Dir.path());

	Write_Policy(Dir.path());

	let Out = Dir.path().join("out");

	let Count = Build::Synthetic::Fn(&Schema, &Dictionary, &Out)
		.expect("synthetic build reads Schema.json");

	assert_eq!(Count, 4);

	assert!(Out.join("extension.js").is_file());

	assert!(Out.join("package.json").is_file());

	assert!(Out.join("Dictionary.json").is_file());

	assert!(Out.join("FuzzSkip.json").is_file());

	let Missing = Dir.path().join("missing.json");

	assert_eq!(
		Build::Synthetic::Fn(&Missing, &Dictionary, &Out),

		Err("Schema_Missing".to_string())
	);
}

#[test]
fn Rest_Compiled_Base_Build_Still_Works() {

	let Dir = tempfile::tempdir().expect("temp dir");

	let Water = Dir.path();

	Write_Dictionary(Water);

	Write_Policy(Water);

	let Out = Dir.path().join("out");

	Build::Fn(Water, &Out).expect("Rest-compiled base build writes");

	let FuzzSkip = Policy_JSON(&Out);

	assert_eq!(FuzzSkip_Surfaces(&FuzzSkip).len(), 1);

	assert_eq!(
		FuzzSkip["FuzzSkip"][0]["Reason"],

		serde_json::json!("opens an external application")
	);

	assert_eq!(FuzzSkip["FuzzSkip"][0]["Strategy"], serde_json::json!("Skip"));

	assert_eq!(Strategy_Entry_Surfaces(&FuzzSkip, "Mock").len(), 5);

	assert_eq!(Strategy_Entry_Surfaces(&FuzzSkip, "Sandbox").len(), 1);

	assert_eq!(Fuzzable_Surfaces(&FuzzSkip).len(), 2);

	let Extension_Text = std::fs::read_to_string(Out.join("extension.js"))
		.expect("read extension.js");

	let Expected = Eliminate::Emit::Form(
		&Out.join("extension.js"),

		Compiled::Text,

		::Extension::Producer,
	)
	.expect("render extension.js");

	assert_eq!(Extension_Text, Expected);

	assert!(!Compiled::Text.is_empty());

	assert!(Compiled::Text.contains("waterProbe.fuzz"));

	assert!(Compiled::Text.contains("waterProbe.ui"));

	// Fuzzer and UI record the exact VS Code surface as Port; ok/fail lives in
	// the flow field and error flag, with step/error detail in the stack.
	assert!(!Compiled::Text.contains("Extension/Fuzz/"));

	assert!(!Compiled::Text.contains("Extension/UI/"));

	assert!(
		Compiled::Text.contains("\"fuzz/\" + (Result.Ok ? \"ok\" : \"fail\")")
	);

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

	let Package:serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(Out.join("package.json")).unwrap(),
	)
	.expect("package.json is valid JSON");

	let Commands = Package_Commands(&Package);

	assert!(Commands.contains("waterProbe.fuzz"));

	assert!(Commands.contains("waterProbe.find"));

	assert!(Commands.contains("waterProbe.ui"));

	assert!(
		Commands.iter().all(|Each| !Each.starts_with("waterProbe.call.")),

		"base build has no schema-derived commands"
	);

	assert_eq!(
		std::fs::read_to_string(Out.join("Dictionary.json")).unwrap(),

		"{\"surfaces\":[]}\n"
	);
}

#[test]
fn FuzzAll_Runs_All_Surfaces_Sequentially_And_Deterministic() {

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

#[test]
fn Build_Refuses_Missing_Policy() {

	let Dir = tempfile::tempdir().expect("temp dir");

	let Water = Dir.path().join("water");

	std::fs::create_dir_all(&Water).expect("water dir");

	Write_Dictionary(&Water);

	let Out = Dir.path().join("out");

	// `<WaterDir>/Policy.json` missing: refuse, write nothing.
	assert_eq!(Build::Fn(&Water, &Out), Err("Policy_Missing".to_string()));

	assert!(!Out.join("extension.js").exists());

	assert!(!Out.join("FuzzSkip.json").exists());

	// Explicit `--policy` path missing: same refusal.
	let Missing = Dir.path().join("missing-Policy.json");

	assert_eq!(
		Build::With_Policy(&Water, &Missing, &Out),

		Err("Policy_Missing".to_string())
	);

	// Synthetic path with WaterDir also refuses a missing policy.
	let Model = Fixture_Model();

	let Schema = Dir.path().join("Schema.json");

	Hosted::JSON::Write(&Schema, &Model).expect("write Schema.json");

	assert_eq!(
		Build::Synthetic::With_WaterDir(&Schema, &Water, None, &Out),

		Err("Policy_Missing".to_string())
	);

	// Legacy Synthetic path derives `<WaterDir>` from `Dictionary.json`'s
	// parent.
	assert_eq!(
		Build::Synthetic::Fn(&Schema, &Water.join("Dictionary.json"), &Out),

		Err("Policy_Missing".to_string())
	);
}

#[test]
fn Build_Derives_FuzzSkip_From_Policy_Data() {

	let Dir = tempfile::tempdir().expect("temp dir");

	let Water = Dir.path().join("water");

	std::fs::create_dir_all(&Water).expect("water dir");

	Write_Dictionary(&Water);

	// No policy in WaterDir: explicit fixture path supplies the policy.
	let Out = Dir.path().join("out");

	Build::With_Policy(&Water, &Fixture_Policy(), &Out)
		.expect("build with fixture policy path");

	let Fixture = Policy_JSON(&Out);

	assert_eq!(FuzzSkip_Surfaces(&Fixture), vec!["VSCodeAPI/env/openExternal"]);

	assert_eq!(
		Fuzzable_Surfaces(&Fixture),

		vec![
			"VSCodeAPI/commands/executeCommand",

			"VSCodeAPI/window/activeTextEditor"
		]
	);

	assert_eq!(
		Strategy_Entry_Surfaces(&Fixture, "Mock"),

		vec![
			"VSCodeAPI/window/showInputBox",

			"VSCodeAPI/window/showOpenDialog",

			"VSCodeAPI/window/showQuickPick",

			"VSCodeAPI/window/showSaveDialog",

			"VSCodeAPI/window/showWorkspaceFolderPick"
		]
	);

	assert_eq!(
		Strategy_Entry_Surfaces(&Fixture, "Sandbox"),

		vec!["VSCodeAPI/workspace/applyEdit"]
	);

	for Key in ["FuzzSkip", "Mock", "Sandbox"] {
		for Entry in
			Fixture[Key].as_array().unwrap_or_else(|| panic!("{Key} array"))

		{
			Assert_Entry_Fields(Entry);
		}
	}

	for Entry in Fixture["FuzzSkip"].as_array().expect("FuzzSkip array") {
		let Reason = Entry["Reason"].as_str().expect("Reason string");

		assert!(!Reason.is_empty(), "skip entry keeps its reason");
	}

	assert_eq!(Fixture["Mock"][0]["Effect"], serde_json::json!("Interactive"));

	assert_eq!(Fixture["Mock"][0]["Strategy"], serde_json::json!("Mock"));

	assert_eq!(Fixture["Sandbox"][0]["Effect"], serde_json::json!("Mutating"));

	assert_eq!(Fixture["Sandbox"][0]["Strategy"], serde_json::json!("Sandbox"));

	// A different policy yields different generated strategy maps: the output
	// is derived from Policy.json, not a Rust-side constant.
	let Custom = Dir.path().join("custom-Policy.json");

	std::fs::write(
		&Custom,

		serde_json::json!({
			"surfaces": [
				{
					"Channel": "custom",
					"Effect": "External",
					"Reason": "custom skip reason",
					"Skip": true,
					"Strategy": "Skip",
					"Surface": "VSCodeAPI/custom/skip"
				},
				{
					"Channel": "custom",
					"Effect": "Read",
					"Reason": "",
					"Skip": false,
					"Strategy": "Fuzz",
					"Surface": "VSCodeAPI/custom/run"
				},
				{
					"Channel": "custom",
					"Effect": "Interactive",
					"Reason": "custom mock reason",
					"Skip": false,
					"Strategy": "Mock",
					"Surface": "VSCodeAPI/custom/mock"
				},
				{
					"Channel": "custom",
					"Effect": "Mutating",
					"Reason": "custom sandbox reason",
					"Skip": false,
					"Strategy": "Sandbox",
					"Surface": "VSCodeAPI/custom/sandbox"
				},
				{
					"Channel": "custom",
					"Effect": "External",
					"Reason": "external wins over fuzz",
					"Skip": false,
					"Strategy": "Fuzz",
					"Surface": "VSCodeAPI/custom/external"
				}
			]
		})
		.to_string(),
	)
	.expect("write custom policy");

	let Custom_Out = Dir.path().join("custom-out");

	Build::With_Policy(&Water, &Custom, &Custom_Out)
		.expect("build with custom policy");

	let Custom_Value = Policy_JSON(&Custom_Out);

	assert_eq!(
		FuzzSkip_Surfaces(&Custom_Value),

		vec!["VSCodeAPI/custom/skip", "VSCodeAPI/custom/external"]
	);

	assert_eq!(
		Custom_Value["FuzzSkip"][0]["Reason"],

		serde_json::json!("custom skip reason")
	);

	// External effect is skipped even when the strategy is Fuzz.
	assert_eq!(Fuzzable_Surfaces(&Custom_Value), vec!["VSCodeAPI/custom/run"]);

	assert_eq!(
		Strategy_Entry_Surfaces(&Custom_Value, "Mock"),

		vec!["VSCodeAPI/custom/mock"]
	);

	assert_eq!(
		Strategy_Entry_Surfaces(&Custom_Value, "Sandbox"),

		vec!["VSCodeAPI/custom/sandbox"]
	);

	assert_eq!(Custom_Value["Mock"][0]["Strategy"], serde_json::json!("Mock"));

	assert_eq!(
		Custom_Value["Sandbox"][0]["Strategy"],

		serde_json::json!("Sandbox")
	);

	// The fixture's surfaces do not leak into a custom-policy build.
	assert!(
		!Custom_Value.to_string().contains("VSCodeAPI/window/showInputBox")
	);
}

#[test]
fn Policy_Parse_Rejects_Malformed_Input() {

	assert_eq!(
		Build::Parse_Policy("{\"surfaces\":[]}").expect("empty policy parses"),

		Vec::new()
	);

	assert!(
		Build::Parse_Policy("not json")
			.expect_err("malformed JSON refused")
			.starts_with("Policy_Invalid:")
	);

	assert!(
		Build::Parse_Policy("{}")
			.expect_err("missing surfaces refused")
			.starts_with("Policy_Invalid:")
	);

	assert!(
		Build::Parse_Policy(
			"{\"surfaces\":[{\"Surface\":\"VSCodeAPI/custom/run\",\"Skip\":\"\
			 yes\"}]}"
		)
		.expect_err("non-boolean Skip refused")
		.starts_with("Policy_Invalid:")
	);

	assert!(
		Build::Parse_Policy("{\"surfaces\":[{\"Skip\":true}]}")
			.expect_err("missing Surface refused")
			.starts_with("Policy_Invalid:")
	);

	assert!(
		Build::Parse_Policy(
			"{\"surfaces\":[{\"Surface\":\"VSCodeAPI/custom/run\",\"Strategy\"\
			 :\"Bogus\"}]}"
		)
		.expect_err("unknown Strategy refused")
		.starts_with("Policy_Invalid:")
	);

	// Backwards compatibility: a policy without Strategy derives it from the
	// legacy Skip flag.
	let Legacy = Build::Parse_Policy(
		"{\"surfaces\":[{\"Surface\":\"VSCodeAPI/legacy/skip\",\"Skip\":true},\
		 {\"Surface\":\"VSCodeAPI/legacy/run\",\"Skip\":false}]}",
	)
	.expect("legacy policy parses");

	assert_eq!(Legacy[0].Strategy, "Skip");

	assert_eq!(Legacy[0].Skip, true);

	assert_eq!(Legacy[1].Strategy, "Fuzz");

	assert_eq!(Legacy[1].Skip, false);
}

#[test]
fn Strategy_Maps_Are_Policy_Derived_And_Selection_Is_Strategy_Aware() {

	let Dir = tempfile::tempdir().expect("temp dir");

	let Water = Dir.path().join("water");

	std::fs::create_dir_all(&Water).expect("water dir");

	Write_Dictionary(&Water);

	let Out = Dir.path().join("out");

	Build::With_Policy(&Water, &Fixture_Policy(), &Out)
		.expect("build with fixture policy");

	let Generated = Policy_JSON(&Out);

	let Policy_Text =
		std::fs::read_to_string(Fixture_Policy()).expect("read fixture policy");

	let Policy:serde_json::Value =
		serde_json::from_str(&Policy_Text).expect("fixture policy JSON");

	let Surfaces = Policy["surfaces"].as_array().expect("surfaces array");

	let mut Expected_Skip:Vec<serde_json::Value> = Vec::new();

	let mut Expected_Fuzz:Vec<String> = Vec::new();

	let mut Expected_Mock:Vec<serde_json::Value> = Vec::new();

	let mut Expected_Sandbox:Vec<serde_json::Value> = Vec::new();

	for Row in Surfaces {
		let Surface = Row["Surface"].as_str().expect("Surface").to_string();

		let Strategy = Row["Strategy"].as_str().expect("Strategy");

		let Effect = Row["Effect"].as_str().expect("Effect");

		let Skip = Row["Skip"].as_bool().unwrap_or(false);

		if Skip || Strategy == "Skip" || Effect == "External" {
			Expected_Skip.push(Row.clone());
		} else if Strategy == "Fuzz" {
			Expected_Fuzz.push(Surface);
		} else if Strategy == "Mock" {
			Expected_Mock.push(Row.clone());
		} else if Strategy == "Sandbox" {
			Expected_Sandbox.push(Row.clone());
		}
	}

	assert_eq!(
		FuzzSkip_Surfaces(&Generated),

		Expected_Skip
			.iter()
			.map(|Row| Row["Surface"].as_str().unwrap().to_string())
			.collect::<Vec<String>>()
	);

	assert_eq!(Fuzzable_Surfaces(&Generated), Expected_Fuzz);

	assert_eq!(
		Strategy_Entry_Surfaces(&Generated, "Mock"),

		Expected_Mock
			.iter()
			.map(|Row| Row["Surface"].as_str().unwrap().to_string())
			.collect::<Vec<String>>()
	);

	assert_eq!(
		Strategy_Entry_Surfaces(&Generated, "Sandbox"),

		Expected_Sandbox
			.iter()
			.map(|Row| Row["Surface"].as_str().unwrap().to_string())
			.collect::<Vec<String>>()
	);

	for (Key, Expected) in [
		("FuzzSkip", &Expected_Skip),

		("Mock", &Expected_Mock),

		("Sandbox", &Expected_Sandbox),
	] {
		let Actual =
			Generated[Key].as_array().unwrap_or_else(|| panic!("{Key} array"));

		assert_eq!(Actual.len(), Expected.len(), "{Key} entry count");

		for (Entry, Row) in Actual.iter().zip(Expected.iter()) {
			Assert_Entry_Fields(Entry);

			for Field in ["Surface", "Effect", "Strategy", "Reason", "Channel"]
			{
				assert_eq!(
					Entry[Field], Row[Field],

					"{Key} {Field} is derived from Policy.json"
				);
			}
		}
	}

	let Text = Compiled::Text;

	// Strategy maps and per-surface dispatch are loaded from FuzzSkip.json.
	for Needle in [
		"function LoadFuzzSkipData(",

		"Array.isArray(Raw.Fuzzable)",

		"Array.isArray(Raw.Mock)",

		"Array.isArray(Raw.Sandbox)",

		"const StrategyBySurface",

		"function RegisterStrategy(",

		"RegisterStrategy(FuzzableEntries, \"Fuzz\")",

		"RegisterStrategy(MockEntries, \"Mock\")",

		"RegisterStrategy(SandboxEntries, \"Sandbox\")",

		"RegisterStrategy(FuzzSkipEntries, \"Skip\")",

		"function StrategyFor(",

		"StrategyFor(Surface) !== \"Skip\"",

		"function RunSurface(",

		"Strategy === \"Skip\"",

		"Strategy === \"Mock\"",

		"Strategy === \"Sandbox\"",

		"MockSurface(Surface, Native)",

		"SandboxSurface(Surface, Native)",

		"FuzzSurface(Surface, Native)",

		"function MockSurface(",

		"function SandboxSurface(",

		"await Value.then(",

		"SandboxIndex += 1;",

		"function MinimalArgs(",

		"workbench.action.closeQuickOpen",

		"function IsUntitled(",

		"untitled:water-sandbox-",

		"Value.scheme === \"untitled\"",

		"\"mock/\" + (Result.Ok ? \"ok\" : \"fail\")",

		"\"sandbox/\" + (Result.Ok ? \"ok\" : \"fail\")",

		"\"fuzz/\" + (Result.Ok ? \"ok\" : \"fail\")",
	] {
		assert!(
			Text.contains(Needle),

			"compiled extension missing strategy logic: {Needle}"
		);
	}

	// No non-Fuzz fixture surface is hardcoded in the compiled extension:
	// every strategy comes from generated FuzzSkip.json data.
	for Row in Surfaces {
		if Row["Strategy"].as_str() == Some("Fuzz") {
			continue;
		}

		let Surface = Row["Surface"].as_str().expect("Surface");

		assert!(
			!Text.contains(&format!("\"{Surface}\"")),

			"hardcoded non-Fuzz surface {Surface} remains in compiled \
			 extension"
		);
	}
}

#[test]
fn Synthetic_Build_Emits_API_JSON_From_Fixture_Schema() {

	let Model = Fixture_Schema_Model();

	let Dir = tempfile::tempdir().expect("temp dir");

	let Dictionary = Write_Dictionary(Dir.path());

	Write_Policy(Dir.path());

	let Out = Dir.path().join("out");

	let Count = Build::Synthetic::Fn(&Fixture_Schema(), &Dictionary, &Out)
		.expect("synthetic build from fixture schema");

	assert_eq!(Count, 1);

	assert!(Out.join("API.json").is_file());

	assert!(Out.join("FuzzSkip.json").is_file());

	let API_Text =
		std::fs::read_to_string(Out.join("API.json")).expect("read API.json");

	let API:serde_json::Value =
		serde_json::from_str(&API_Text).expect("API.json is valid JSON");

	// The emitted map is exactly the schema's first-overload parameter map
	// derived from fixture facts (no hardcoded API list).
	let Expected = serde_json::to_value(::Schema::Schema::API_Params(&Model))
		.expect("API_Params serializes");

	assert_eq!(API, Expected);

	let Show = API["window.showInformationMessage"]
		.as_array()
		.expect("showInformationMessage params");

	// First overload wins: message: string, items: any[] (optional).
	assert_eq!(Show.len(), 2);

	assert_eq!(Show[0]["name"], serde_json::json!("message"));

	assert_eq!(Show[0]["type"], serde_json::json!("string"));

	assert_eq!(Show[0]["optional"], serde_json::json!(false));

	assert_eq!(Show[1]["name"], serde_json::json!("items"));

	assert_eq!(Show[1]["type"], serde_json::json!("any[]"));

	assert_eq!(Show[1]["optional"], serde_json::json!(true));

	let Open = API["workspace.openTextDocument"]
		.as_array()
		.expect("openTextDocument params");

	assert_eq!(Open.len(), 2);

	assert_eq!(Open[0]["type"], serde_json::json!("Uri"));

	assert_eq!(Open[1]["optional"], serde_json::json!(true));

	let Register = API["languages.registerHoverProvider"]
		.as_array()
		.expect("registerHoverProvider params");

	assert_eq!(Register.len(), 2);

	assert_eq!(Register[0]["type"], serde_json::json!("DocumentSelector"));

	assert_eq!(Register[1]["type"], serde_json::json!("HoverProvider"));

	// The synthetic extension loads the generated map and synthesizes typed
	// arguments with a fuzzy fallback; no per-API method list is embedded.
	let Extension_Text = std::fs::read_to_string(Out.join("extension.js"))
		.expect("read extension.js");

	Assert_Js_Parses(&Extension_Text);

	for Needle in [
		"\"API.json\"",

		"function LoadAPIParams(",

		"function BuildTypedArgs(",

		"function TypedSample(",

		"function SurfaceMethodKey(",

		"VSCode.Uri.file(\"/tmp/water-probe\")",

		"new VSCode.Position(0, 0)",

		"new VSCode.Range(0, 0, 0, 0)",

		"CancellationTokenSource",

		"Typed !== null",

		"SampleFor(Member, Index)",
	] {
		assert!(
			Extension_Text.contains(Needle),

			"generated extension missing typed-args logic: {Needle}"
		);
	}

	assert!(
		!Extension_Text.contains("\"window.showInformationMessage\""),

		"API method list must not be hardcoded in extension.js"
	);

	// The fixture schema has no comments API entry: no comments call site or
	// surface is emitted and the extras map stays empty.
	assert!(
		!Extension_Text.contains("VSCode.comments.createCommentController")
	);

	assert!(
		!Extension_Text
			.contains("\"VSCodeAPI/comments/createCommentController\"")
	);

	assert!(Extension_Text.contains("const __WaterSyntheticExtras = {};"));
}

#[test]
fn Synthetic_Emits_Comments_Controller_Call_Site_With_Disposal() {

	let Model = ::Schema::Schema::Parse::Fn_With_API(
		&Fixture_Features(),

		&Fixture_ExtHost(),

		&Fixture_VSCode_Dts(),
	)
	.expect("fixture schema with API parses");

	let Dir = tempfile::tempdir().expect("temp dir");

	let Dictionary = Write_Dictionary(Dir.path());

	Write_Policy(Dir.path());

	let Out = Dir.path().join("out");

	Synthetic::Fn(&Model, &Dictionary, &Out)
		.expect("synthetic package writes with API");

	let Extension_Text = std::fs::read_to_string(Out.join("extension.js"))
		.expect("read extension.js");

	Assert_Js_Parses(&Extension_Text);

	assert!(Extension_Text.contains("function __WaterSyntheticDispose("));

	assert!(
		Extension_Text
			.contains("VSCode.comments.createCommentController(\"\", \"\")"),

		"schema-derived comments call site missing"
	);

	assert!(Extension_Text.contains("__WaterSyntheticDispose(Controller);"));

	assert!(
		Extension_Text
			.contains("\"VSCodeAPI/comments/createCommentController\""),

		"exact comments surface missing"
	);

	assert!(Extension_Text.contains("__WaterSyntheticExtras"));

	assert!(Extension_Text.contains("Object.keys(__WaterSyntheticExtras)"));
}

#[test]
fn Typed_Args_Are_Synthesized_From_Fixture_API_Map() {

	let Dir = tempfile::tempdir().expect("temp dir");

	let Dictionary = Write_Dictionary(Dir.path());

	Write_Policy(Dir.path());

	let Out = Dir.path().join("out");

	Build::Synthetic::Fn(&Fixture_Schema(), &Dictionary, &Out)
		.expect("synthetic build from fixture schema");

	let Results = Run_Typed_Args(
		&Out,

		&[
			"VSCodeAPI/window/showInformationMessage",

			"VSCodeAPI/workspace/openTextDocument",

			"VSCodeAPI/languages/registerHoverProvider",

			"VSCodeAPI/window/showTextDocument",

			"VSCodeAPI/window/showQuickPick",

			"VSCodeAPI/chat/createChatParticipant",

			"VSCodeAPI/window/notInFixture",
		],
	);

	// string -> "water"; trailing optional ...items omitted.
	assert_eq!(
		Results["VSCodeAPI/window/showInformationMessage"],

		serde_json::json!(["water"])
	);

	// Uri -> vscode.Uri.file("/tmp/water-probe"); optional options omitted.
	assert_eq!(
		Results["VSCodeAPI/workspace/openTextDocument"],

		serde_json::json!([{
			"fsPath": "/tmp/water-probe",
			"path": "/tmp/water-probe",
			"scheme": "file"
		}])
	);

	// DocumentSelector -> "*"; provider object -> {}.
	assert_eq!(
		Results["VSCodeAPI/languages/registerHoverProvider"],

		serde_json::json!(["*", {}])
	);

	// TextDocument -> opened untitled probe document; optional column omitted.
	assert_eq!(
		Results["VSCodeAPI/window/showTextDocument"],

		serde_json::json!([{
			"kind": "TextDocument",
			"uri": {
				"path": "untitled:water-probe.ts",
				"scheme": "untitled"
			}
		}])
	);

	// string[] -> []; optional options omitted.
	assert_eq!(
		Results["VSCodeAPI/window/showQuickPick"],

		serde_json::json!([[]])
	);

	// ChatRequestHandler -> real callable function, not undefined/null.
	assert_eq!(
		Results["VSCodeAPI/chat/createChatParticipant"],

		serde_json::json!(["water", "__function__"])
	);

	// Method absent from the generated API map -> null so FuzzSurface falls
	// back to fuzzy samples.
	assert_eq!(
		Results["VSCodeAPI/window/notInFixture"],

		serde_json::Value::Null
	);
}

/// Proves `Build::Copy_UI` and both base and synthetic builds copy
/// `WaterDir/UI.json` to `Out/UIScenarios.json`, and copy nothing when the
/// generated table is absent.
#[test]
fn UI_Scenarios_Copy_From_Generated_Table() {

	let Dir = tempfile::tempdir().expect("temp dir");

	let Dictionary = Write_Dictionary(Dir.path());

	Write_Policy(Dir.path());

	let UI = Dir.path().join("UI.json");

	Hosted::JSON::Write(
		&UI,

		&serde_json::json!({
			"counts": {
				"commands": 1,
				"menus": 0,
				"scenarios": 1,
				"views": 0
			},
			"scenarios": [
				{
					"Command": "water.hello",
					"Id": "command:water.hello",
					"Kind": "command",
					"Title": "Water Hello"
				}
			],
			"source": "extensions"
		}),
	)
	.expect("write UI.json");

	let Expected = std::fs::read(&UI).expect("read UI.json");

	// Direct copy helper.
	let Copy_Out = Dir.path().join("copy");

	std::fs::create_dir_all(&Copy_Out).expect("create copy out");

	Build::Copy_UI(Dir.path(), &Copy_Out).expect("copy UI scenarios");

	assert_eq!(
		std::fs::read(Copy_Out.join("UIScenarios.json"))
			.expect("read copied scenarios"),

		Expected
	);

	// Base build copies the generated scenario table.
	let Base_Out = Dir.path().join("base");

	Build::Fn(Dir.path(), &Base_Out).expect("base build");

	assert_eq!(
		std::fs::read(Base_Out.join("UIScenarios.json"))
			.expect("read base scenarios"),

		Expected
	);

	// Synthetic build copies the generated scenario table too.
	let Synthetic_Out = Dir.path().join("synthetic");

	Build::Synthetic::Fn(&Fixture_Schema(), &Dictionary, &Synthetic_Out)
		.expect("synthetic build");

	assert_eq!(
		std::fs::read(Synthetic_Out.join("UIScenarios.json"))
			.expect("read synthetic scenarios"),

		Expected
	);

	// Absent source copies nothing on the helper and base build paths.
	std::fs::remove_file(&UI).expect("remove UI.json");

	let Missing_Out = Dir.path().join("missing");

	std::fs::create_dir_all(&Missing_Out).expect("create missing out");

	Build::Copy_UI(Dir.path(), &Missing_Out).expect("copy absent UI");

	assert!(
		!Missing_Out.join("UIScenarios.json").exists(),

		"absent UI.json copies nothing"
	);

	let Missing_Base = Dir.path().join("missing-base");

	Build::Fn(Dir.path(), &Missing_Base).expect("base build without UI.json");

	assert!(
		!Missing_Base.join("UIScenarios.json").exists(),

		"base build without UI.json copies nothing"
	);
}
