//! # Flow::Test::Flow: fixpoint and selfcheck contract
//!
//! ## Contract
//!
//! - `Model() -> Model`: the fixture schema - the 14 `ILanguageFeaturesService`
//!   fields plus the matching `register*Provider` methods.
//! - `Tree() -> (TempDir, PathBuf, PathBuf)`: builds a temporary Land-shaped
//!   tree with `Element/Common` ProviderType, a sibling `Element/Mountain`,
//!   vendored-Editor-shaped schema TypeScript sources from `Schema::Fixture`, a
//!   minimal `extHost.protocol.ts` fixture naming the exact
//!   `ExtHostLanguageFeaturesShape` methods, and a prepared
//!   `Element/Water/Target` (schema, dictionary, map, events).
//! - Proves a stable fixpoint: the second pass repeats the digest and the loop
//!   stops with `stable: true` and two pass records.
//! - Proves changing `Policy.json` changes the digest and the recorded pass
//!   digest.
//! - Proves a cap of one pass stops with `stable: false`, and zero passes is
//!   refused with `MaxPasses_Must_Be_Positive`.
//! - Proves offline pass records carry no `live` marker.
//! - Proves `Flow::Live_Probe` refuses a missing probe with
//!   `Probe_Missing:<path>` before running any pass or writing `Flow.json`.
//! - Proves `Selfcheck::Fn` reports `ok: true` with every gate in order when
//!   the gates and `Policy.json` hold, records `ok: false` checks while still
//!   writing `Selfcheck.json` when `Policy.json`, `RouteState.json` or all
//!   inputs are missing, and fails the `naming` check when an emitted
//!   identifier is not in the schema or dictionary. The bounded `tests` gate is
//!   reported last and skips with a passing detail while running inside this
//!   test binary.
//!
//! ## Limits
//!
//! - Fixture tests over temporary directories; they do not run against the real
//!   Land tree or a live server.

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

use serde_json::{Value, json};
use tempfile::TempDir;
use Hosted::JSON;
use ::Flow::{Flow, Selfcheck};
use ::Schema::Schema::{Field, Interface, Method, Method_Param, Model};

/// The fixture schema model: the 14 fields used by the fixture ProviderType
/// plus the matching `register*Provider` methods.
fn Model() -> Model {
	Model {
		Interfaces:vec![Interface {
			Name:"ILanguageFeaturesService".into(),

			Fields:vec![
				Field_Fn("completionProvider", "CompletionItemProvider"),
				Field_Fn("hoverProvider", "HoverProvider"),
				Field_Fn("definitionProvider", "DefinitionProvider"),
				Field_Fn("typeDefinitionProvider", "TypeDefinitionProvider"),
				Field_Fn("implementationProvider", "ImplementationProvider"),
				Field_Fn("referenceProvider", "ReferenceProvider"),
				Field_Fn("codeActionProvider", "CodeActionProvider"),
				Field_Fn(
					"documentFormattingEditProvider",
					"DocumentFormattingEditProvider",
				),
				Field_Fn("linkProvider", "DocumentLinkProvider"),
				Field_Fn("inlayHintsProvider", "InlayHintsProvider"),
				Field_Fn(
					"documentSemanticTokensProvider",
					"DocumentSemanticTokensProvider",
				),
				Field_Fn("colorProvider", "ColorProvider"),
				Field_Fn(
					"documentDropEditProvider",
					"DocumentDropEditProvider",
				),
				Field_Fn(
					"inlineCompletionsProvider",
					"InlineCompletionItemProvider",
				),
			],

			Methods:Vec::new(),
		}],

		API:Vec::new(),

		Methods:vec![
			Method_Fn(
				"registerCompletionItemProvider",
				&["registerCompletionItemProvider"],
			),
			Method_Fn("registerHoverProvider", &["registerHoverProvider"]),
			Method_Fn(
				"registerDefinitionProvider",
				&["registerDefinitionProvider"],
			),
			Method_Fn(
				"registerTypeDefinitionProvider",
				&["registerTypeDefinitionProvider"],
			),
			Method_Fn(
				"registerImplementationProvider",
				&["registerImplementationProvider"],
			),
			Method_Fn(
				"registerReferenceProvider",
				&["registerReferenceProvider"],
			),
			Method_Fn(
				"registerCodeActionsProvider",
				&["registerCodeActionProvider"],
			),
			Method_Fn(
				"registerDocumentFormattingEditProvider",
				&["registerDocumentFormattingEditProvider"],
			),
			Method_Fn(
				"registerDocumentLinkProvider",
				&["registerDocumentLinkProvider"],
			),
			Method_Fn(
				"registerInlayHintsProvider",
				&["registerInlayHintsProvider"],
			),
			Method_Fn(
				"registerDocumentSemanticTokensProvider",
				&["registerDocumentSemanticTokensProvider"],
			),
			Method_Fn("registerColorProvider", &["registerColorProvider"]),
			Method_Fn(
				"registerDocumentDropEditProvider",
				&["registerDocumentDropEditProvider"],
			),
			Method_Fn(
				"registerInlineCompletionsProvider",
				&["registerInlineCompletionsProvider"],
			),
		],

		Types:Default::default(),
	}
}

/// One readonly `LanguageFeatureRegistry<Type>` field of the fixture model.
fn Field_Fn(Name:&str, Type:&str) -> Field {
	Field {
		Name:Name.into(),

		Type:format!("LanguageFeatureRegistry<{Type}>"),

		Readonly:true,
	}
}

/// One `languages` namespace method of the fixture model with its target
/// symbols.
fn Method_Fn(Name:&str, Target:&[&str]) -> Method {
	Method {
		Name:Name.into(),

		Namespace:"languages".into(),

		Signature:format!(
			"{Name}(selector: DocumentSelector, provider: Provider): \
			 Disposable"
		),

		Target:Target.iter().map(|Item| (*Item).to_string()).collect(),

		Params:vec![
			Method_Param {
				Name:"selector".into(),

				Type:"DocumentSelector".into(),

				Optional:false,

				Rest:false,
			},
			Method_Param {
				Name:"provider".into(),

				Type:"Provider".into(),

				Optional:false,

				Rest:false,
			},
		],

		Return:"Disposable".into(),
	}
}

/// Writes a valid R2P2 `RouteState.json` whose listed surfaces are corroborated
/// `ProductTile` rows; other states are empty. This is a fixture ledger for the
/// product-boundary Emit gate, not a promotion shortcut: real ledgers start
/// with zero `ProductTile` rows until promotions land.
fn Write_RouteState(WaterDir:&Path, Product:&[String]) {
	let mut Names = Product.to_vec();

	Names.sort();

	Names.dedup();

	let Count = Names.len();

	let Rows:Vec<Value> = Names
		.iter()
		.map(|Surface| {
			json!({
				"Classification": "Observed",
				"Corroborated": true,
				"From": "Corroborated",
				"Gate": true,
				"Policy": Value::Null,
				"Product": true,
				"State": "ProductTile",
				"Surface": Surface,
				"Witness": Value::Null,
			})
		})
		.collect();

	JSON::Write::Fn(
		&WaterDir.join("RouteState.json"),
		&json!({
			"basis": "fixture RouteState ledger",
			"classifications": {
				"control": [],
				"gap": [],
				"policySkipped": [],
				"unobservable": [],
			},
			"counts": {
				"Classified": 0,
				"Corroborated": 0,
				"DriverCandidate": 0,
				"Gap": 0,
				"Observed": 0,
				"ProductTile": Count,
				"policyRows": 0,
				"routeControl": 0,
				"routeDeclared": 0,
				"routeGap": 0,
				"routeObserved": 0,
				"routePolicyMissing": 0,
				"routePolicySkipped": 0,
				"routeUnmatched": 0,
				"routeUnobservable": 0,
				"total": Count,
				"unobservableRows": 0,
			},
			"demotions": [],
			"inputs": {
				"Coverage": { "path": "Coverage.json", "present": false },
				"Policy": { "path": "Policy.json", "present": false, "rows": 0 },
				"Unobservable": {
					"path": "Unobservable.json",
					"present": false,
					"rows": 0,
				},
			},
			"policyMissing": [],
			"promotions": [],
			"schema": "RouteState/0.0.1",
			"states": {
				"Classified": [],
				"Corroborated": [],
				"DriverCandidate": [],
				"Gap": [],
				"Observed": [],
				"ProductTile": Names,
			},
			"surfaces": Rows,
			"unmatched": [],
			"witnesses": {},
		}),
	)
	.expect("write RouteState.json");
}

/// Builds a temporary Land-shaped tree with `Element/Common` ProviderType, a
/// sibling `Element/Mountain`, the vendored-Editor-shaped schema TypeScript
/// sources generated by `Schema::Fixture`, and a prepared
/// `Element/Water/Target` (dictionary, map, events, RouteState).
fn Tree() -> (TempDir, PathBuf, PathBuf) {
	let Root = tempfile::tempdir().expect("temp dir");

	let Base = Root.path();

	let CommonDTO = Base
		.join("Element")
		.join("Common")
		.join("Configuration")
		.join("Source")
		.join("LanguageFeature")
		.join("DTO");

	std::fs::create_dir_all(&CommonDTO).expect("create DTO dir");

	std::fs::copy(
		Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("Test")
			.join("Fixtures")
			.join("ProviderType.rs"),
		CommonDTO.join("ProviderType.rs"),
	)
	.expect("copy ProviderType fixture");

	std::fs::create_dir_all(Base.join("Element").join("Mountain"))
		.expect("create Mountain dir");

	let WaterDir = Base.join("Element").join("Water").join("Target");

	std::fs::create_dir_all(&WaterDir).expect("create Water dir");

	let Editor = Base
		.join("Dependency")
		.join("Microsoft")
		.join("Dependency")
		.join("Editor");

	let FeaturesDir = Editor
		.join("src")
		.join("vs")
		.join("editor")
		.join("common")
		.join("services");

	let ExtHostDir = Editor
		.join("src")
		.join("vs")
		.join("workbench")
		.join("api")
		.join("common");

	std::fs::create_dir_all(&FeaturesDir).expect("create features dir");

	std::fs::create_dir_all(&ExtHostDir).expect("create extHost dir");

	let Staging = Base.join("GeneratedSchema");

	::Schema::Fixture::Fn(&Model(), &Staging)
		.expect("schema fixture generated");

	std::fs::copy(
		Staging.join("languageFeatures.ts"),
		FeaturesDir.join("languageFeatures.ts"),
	)
	.expect("copy languageFeatures fixture");

	std::fs::copy(
		Staging.join("extHost.api.impl.ts"),
		ExtHostDir.join("extHost.api.impl.ts"),
	)
	.expect("copy extHost fixture");

	std::fs::write(
		ExtHostDir.join("extHost.protocol.ts"),
		concat!(
			"export interface ExtHostLanguageFeaturesShape {\n",
			"	$provideCompletionItems(handle: number): void;\n",
			"	$provideHover(handle: number): void;\n",
			"	$provideSignatureHelp(handle: number): void;\n",
			"	$provideDefinition(handle: number): void;\n",
			"	$provideTypeDefinition(handle: number): void;\n",
			"	$provideImplementation(handle: number): void;\n",
			"	$provideReferences(handle: number): void;\n",
			"	$provideDocumentHighlights(handle: number): void;\n",
			"	$provideDocumentSymbols(handle: number): void;\n",
			"	$provideWorkspaceSymbols(handle: number): void;\n",
			"	$provideCodeActions(handle: number): void;\n",
			"	$provideCodeLenses(handle: number): void;\n",
			"	$provideDocumentFormattingEdits(handle: number): void;\n",
			"	$provideDocumentRangeFormattingEdits(handle: number): void;\n",
			"	$provideOnTypeFormattingEdits(handle: number): void;\n",
			"	$provideRenameEdits(handle: number): void;\n",
			"	$provideDocumentLinks(handle: number): void;\n",
			"	$provideDocumentColors(handle: number): void;\n",
			"	$provideFoldingRanges(handle: number): void;\n",
			"	$provideDeclaration(handle: number): void;\n",
			"	$provideSelectionRanges(handle: number): void;\n",
			"	$provideInlayHints(handle: number): void;\n",
			"	$provideDocumentSemanticTokens(handle: number): void;\n",
			"	$provideLinkedEditingRanges(handle: number): void;\n",
			"	$provideEvaluatableExpression(handle: number): void;\n",
			"	$provideInlineValues(handle: number): void;\n",
			"	$providePasteEdits(handle: number): void;\n",
			"	$provideDocumentOnDropEdits(handle: number): void;\n",
			"	$provideInlineCompletions(handle: number): void;\n",
			"	$provideMultiDocumentHighlights(handle: number): void;\n",
			"	$prepareCallHierarchy(handle: number): void;\n",
			"	$resolveRenameLocation(handle: number): void;\n",
			"	$prepareTypeHierarchy(handle: number): void;\n",
			"}\n",
		),
	)
	.expect("write extHost.protocol.ts fixture");

	let DTSDir = Editor.join("src").join("vscode-dts");

	std::fs::create_dir_all(&DTSDir).expect("create vscode-dts dir");

	std::fs::write(
		DTSDir.join("vscode.d.ts"),
		"declare module 'vscode' {\n}\n",
	)
	.expect("write vscode.d.ts fixture");

	JSON::Write::Fn(&WaterDir.join("Schema.json"), &Model())
		.expect("write Schema.json");

	JSON::Write::Fn(
		&WaterDir.join("Dictionary.json"),
		&json!({
			"surfaces": [
				"VSCodeAPI/languages/registerHoverProvider",
				"VSCodeAPI/tasks/fetchTasks"
			]
		}),
	)
	.expect("write Dictionary.json");

	let MapDir = WaterDir.join("Map");

	std::fs::create_dir_all(&MapDir).expect("create Map dir");

	JSON::Write::Fn(
		&MapDir.join("Mountain.json"),
		&json!({
			"files": [
				{
					"candidate": "VSCodeAPI/languages/registerHoverProvider",
					"match": "exact",
					"score": 1,
					"surface": "VSCodeAPI/languages/registerHoverProvider",
					"tile": "Mountain/VSCodeAPI/languages/registerHoverProvider"
				},
				{
					"candidate": "VSCodeAPI/tasks/fetchTasks",
					"match": "exact",
					"score": 1,
					"surface": "VSCodeAPI/tasks/fetchTasks",
					"tile": "Mountain/VSCodeAPI/tasks/fetchTasks"
				}
			],
			"route": "Mountain"
		}),
	)
	.expect("write map");

	let EventsDir = WaterDir.join("Harness");

	std::fs::create_dir_all(&EventsDir).expect("create Harness dir");

	let Events = vec![
		json!({
			"ArgsBytes": 4,
			"DurationMS": 0,
			"Error": false,
			"Flow": "flow",
			"PID": 1,
			"Port": "VSCodeAPI/languages/registerHoverProvider",
			"ResultBytes": 8,
			"Stack": []
		}),
		json!({
			"ArgsBytes": 3,
			"DurationMS": 0,
			"Error": false,
			"Flow": "flow",
			"PID": 1,
			"Port": "VSCodeAPI/tasks/fetchTasks",
			"ResultBytes": 1,
			"Stack": []
		}),
	];

	JSON::Write::Fn(
		&EventsDir.join("Events.json"),
		&json!({
			"drained": [{ "events": Events, "target": "ws://127.0.0.1:9231/test" }],
			"events": Events,
			"targets": ["ws://127.0.0.1:9231/test"]
		}),
	)
	.expect("write events");

	Write_RouteState(
		&WaterDir,
		&[
			"VSCodeAPI/languages/registerHoverProvider".to_string(),
			"VSCodeAPI/tasks/fetchTasks".to_string(),
		],
	);

	(Root, Editor, WaterDir)
}

/// The named check record from a selfcheck value.
fn Check_Of<'a>(Value:&'a Value, Name:&str) -> &'a Value {
	Value
		.get("checks")
		.and_then(|Item| Item.as_array())
		.expect("checks array")
		.iter()
		.find(|Item| {
			Item.get("name").and_then(|Each| Each.as_str()) == Some(Name)
		})
		.unwrap_or_else(|| panic!("missing check {Name}"))
}

/// Proves a stable fixpoint stops on the second pass with two identical
/// digests and writes `Flow.json` equal to the returned value.
#[test]
fn Stable_Fixpoint_Stops_When_Digest_Repeats() {
	let (_Root, Editor, Dir) = Tree();

	let Value = Flow::Fn(&Editor, &Dir, 5).expect("flow");

	assert_eq!(Value.get("stable").and_then(Value::as_bool), Some(true));

	assert_eq!(Value.get("maxPasses").and_then(Value::as_u64), Some(5));

	let Passes =
		Value.get("passes").and_then(Value::as_array).expect("passes array");

	assert_eq!(Passes.len(), 2, "stable fixpoint must stop on the second pass");

	assert_eq!(Passes[0].get("pass").and_then(Value::as_u64), Some(1));

	assert_eq!(Passes[1].get("pass").and_then(Value::as_u64), Some(2));

	let First =
		Passes[0].get("digest").and_then(Value::as_str).expect("digest 1");

	assert_eq!(
		First,
		Passes[1].get("digest").and_then(Value::as_str).expect("digest 2")
	);

	assert_eq!(First.len(), 64);

	assert_eq!(Flow::Digest::Digest_Fn::Fn(&Dir).expect("digest"), First);

	assert_eq!(
		Passes[1].pointer("/coverage/declared").and_then(Value::as_u64),
		Some(30)
	);

	assert_eq!(
		Passes[1].pointer("/coverage/observed").and_then(Value::as_u64),
		Some(2)
	);

	assert_eq!(
		Passes[1].pointer("/parity/match").and_then(Value::as_u64),
		Some(2)
	);

	assert_eq!(
		Passes[1].pointer("/parity/mismatch").and_then(Value::as_u64),
		Some(0)
	);

	assert_eq!(
		Passes[1].pointer("/parity/unexercised").and_then(Value::as_u64),
		Some(13)
	);

	for Key in ["declared", "observed", "gap"] {
		assert!(
			Passes[0].pointer(&format!("/coverage/{Key}")).is_some(),
			"missing coverage.{Key}"
		);
	}

	for Key in ["match", "mismatch", "expected", "unexercised"] {
		assert!(
			Passes[0].pointer(&format!("/parity/{Key}")).is_some(),
			"missing parity.{Key}"
		);
	}

	assert_eq!(
		JSON::Read::Fn(&Dir.join("Flow.json")).expect("Flow.json parses"),
		Value
	);

	assert!(
		Dir.join("Mountain/Configuration/Generated/Water/Surfaces.rs")
			.is_file()
	);
}

/// Proves a one-pass cap ends with `stable: false` and zero passes is refused
/// with `MaxPasses_Must_Be_Positive`.
#[test]
fn Max_Passes_Caps_Without_Stable() {
	let (_Root, Editor, Dir) = Tree();

	let Value = Flow::Fn(&Editor, &Dir, 1).expect("flow");

	assert_eq!(Value.get("stable").and_then(Value::as_bool), Some(false));

	assert_eq!(Value.get("maxPasses").and_then(Value::as_u64), Some(1));

	assert_eq!(
		Value.get("passes").and_then(Value::as_array).map(Vec::len),
		Some(1)
	);

	let Error =
		Flow::Fn(&Editor, &Dir, 0).expect_err("zero passes must refuse");

	assert!(Error.contains("MaxPasses_Must_Be_Positive"), "{Error}");
}

/// Proves no pass record carries a `live` marker.
#[test]
fn Offline_Passes_Carry_No_Live_Marker() {
	let (_Root, Editor, Dir) = Tree();

	let Value = Flow::Fn(&Editor, &Dir, 3).expect("flow");

	for Item in
		Value.get("passes").and_then(Value::as_array).expect("passes array")
	{
		assert!(
			Item.get("live").is_none(),
			"offline pass must not carry a live marker: {Item}"
		);
	}
}

/// Proves `Flow::Live_Probe` refuses a missing default or explicit probe with
/// `Probe_Missing:<path>` and writes no `Flow.json`.
#[test]
fn Live_Refuses_When_Probe_Is_Missing() {
	let (_Root, Editor, Dir) = Tree();

	let Expected = Dir.join("debug").join("probe.node");

	let Error = Flow::Live_Probe(&Editor, &Dir, 2, "")
		.expect_err("live flow must refuse without a probe");

	assert!(
		Error.contains("Probe_Missing:"),
		"expected typed Probe_Missing error: {Error}"
	);

	assert!(
		Error.contains(&Expected.display().to_string()),
		"expected missing probe path {}: {Error}",
		Expected.display()
	);

	let Explicit = Dir.join("absent").join("probe.node");

	let Error = Flow::Live_Probe(&Editor, &Dir, 2, &Explicit.to_string_lossy())
		.expect_err("live flow must refuse an explicit missing probe");

	assert!(
		Error.contains(&format!("Probe_Missing:{}", Explicit.display())),
		"expected explicit probe path: {Error}"
	);

	assert!(
		!Dir.join("Flow.json").is_file(),
		"probe refusal must happen before writing Flow.json"
	);
}

/// Proves `Policy.json` enters the digest: rewriting it changes the pass digest
/// and the last pass digest matches the current directory.
#[test]
fn Changed_Digest_Tracks_Policy_Changes() {
	let (_Root, Editor, Dir) = Tree();

	let First = Flow::Fn(&Editor, &Dir, 3).expect("first flow");

	let First_Digest = First
		.pointer("/passes/0/digest")
		.and_then(Value::as_str)
		.expect("first digest")
		.to_string();

	JSON::Write::Fn(&Dir.join("Policy.json"), &json!({ "surfaces": [] }))
		.expect("write Policy.json");

	let Second = Flow::Fn(&Editor, &Dir, 3).expect("second flow");

	let Second_Digest = Second
		.pointer("/passes/0/digest")
		.and_then(Value::as_str)
		.expect("second digest")
		.to_string();

	assert_ne!(
		First_Digest, Second_Digest,
		"Policy.json must enter the digest"
	);

	assert_eq!(
		Second.get("stable").and_then(Value::as_bool),
		Some(true),
		"policy-bearing flow still reaches a fixpoint"
	);

	JSON::Write::Fn(
		&Dir.join("Policy.json"),
		&json!({ "surfaces": [{ "Surface": "VSCodeAPI/tasks/fetchTasks" }] }),
	)
	.expect("rewrite Policy.json");

	let Third = Flow::Fn(&Editor, &Dir, 3).expect("third flow");

	let Third_Digest = Third
		.pointer("/passes/0/digest")
		.and_then(Value::as_str)
		.expect("third digest");

	assert_ne!(
		Second_Digest, Third_Digest,
		"changed policy must change digest"
	);

	assert_eq!(
		Third_Digest,
		Flow::Digest::Digest_Fn::Fn(&Dir).expect("digest"),
		"last pass digest must match the current directory"
	);
}

/// Proves every selfcheck gate passes in order when the gates and
/// `Policy.json` hold, and `Selfcheck.json` matches the returned value.
#[test]
fn Selfcheck_Passes_When_Gates_And_Policy_Hold() {
	let (_Root, _Editor, Dir) = Tree();

	let mut Skipped:Vec<Value> = Model()
		.Methods
		.iter()
		.map(|Method| {
			json!({
				"Skip": true,
				"Strategy": "Skip",
				"Surface": format!("VSCodeAPI/{}/{}", Method.Namespace, Method.Name)
			})
		})
		.collect();

	Skipped.push(json!({
		"Skip": true,
		"Strategy": "Skip",
		"Surface": "VSCodeAPI/tasks/fetchTasks"
	}));

	JSON::Write::Fn(&Dir.join("Policy.json"), &json!({ "surfaces": Skipped }))
		.expect("write Policy.json");

	let Generated = Dir.join("Generated").join("Water");

	std::fs::create_dir_all(&Generated).expect("create Generated/Water");

	JSON::Write::Fn(
		&Generated.join("ILanguageFeaturesService.json"),
		&json!({
			"hoverProvider": "VSCodeAPI/languages/registerHoverProvider"
		}),
	)
	.expect("write Generated/Water map");

	let Value = Selfcheck::Fn(&Dir).expect("selfcheck");

	assert_eq!(Value.get("ok").and_then(Value::as_bool), Some(true));

	let Names:Vec<&str> = Value
		.get("checks")
		.and_then(Value::as_array)
		.expect("checks array")
		.iter()
		.map(|Item| Item.get("name").and_then(Value::as_str).expect("name"))
		.collect();

	assert_eq!(
		Names,
		vec![
			"coverage",
			"route",
			"route_state",
			"reverse",
			"reverse_determinism",
			"parity",
			"parity_determinism",
			"naming",
			"fixture_round_trip",
			"fixture_determinism",
			"policy",
			"receipts",
			"tests"
		]
	);

	for Name in Names {
		let Check = Check_Of(&Value, Name);

		assert_eq!(
			Check.get("ok").and_then(Value::as_bool),
			Some(true),
			"check {Name} failed: {Check}"
		);

		assert!(
			Check.get("detail").and_then(Value::as_str).is_some(),
			"check {Name} missing detail"
		);
	}

	assert!(Dir.join("receipts/Parity.json").is_file());

	assert_eq!(
		JSON::Read::Fn(&Dir.join("Selfcheck.json"))
			.expect("Selfcheck.json parses"),
		Value
	);
}

/// Proves a missing `Policy.json` fails only the `policy` check and still
/// writes `Selfcheck.json`.
#[test]
fn Selfcheck_Fails_When_Policy_Is_Missing() {
	let (_Root, _Editor, Dir) = Tree();

	let Value = Selfcheck::Fn(&Dir).expect("selfcheck");

	assert_eq!(Value.get("ok").and_then(Value::as_bool), Some(false));

	let Policy = Check_Of(&Value, "policy");

	assert_eq!(Policy.get("ok").and_then(Value::as_bool), Some(false));

	assert!(
		Policy
			.get("detail")
			.and_then(Value::as_str)
			.unwrap_or("")
			.contains("Policy.json"),
		"policy detail must name Policy.json: {Policy}"
	);

	for Name in [
		"coverage",
		"route_state",
		"reverse",
		"reverse_determinism",
		"parity",
		"parity_determinism",
		"naming",
		"fixture_round_trip",
		"fixture_determinism",
		"receipts",
		"tests",
	] {
		assert_eq!(
			Check_Of(&Value, Name).get("ok").and_then(Value::as_bool),
			Some(true),
			"check {Name} should pass"
		);
	}

	assert!(Dir.join("Selfcheck.json").is_file());
}

/// Proves a missing `RouteState.json` fails the `route_state` check while the
/// rest of the sweep still reports and writes `Selfcheck.json`.
#[test]
fn Selfcheck_Fails_When_RouteState_Is_Missing() {
	let (_Root, _Editor, Dir) = Tree();

	std::fs::remove_file(Dir.join("RouteState.json"))
		.expect("remove RouteState.json");

	let Value = Selfcheck::Fn(&Dir).expect("selfcheck writes report");

	assert_eq!(Value.get("ok").and_then(Value::as_bool), Some(false));

	let Route_State = Check_Of(&Value, "route_state");

	assert_eq!(Route_State.get("ok").and_then(Value::as_bool), Some(false));

	let Detail = Route_State
		.get("detail")
		.and_then(Value::as_str)
		.expect("route_state detail");

	assert!(Detail.contains("RouteState"), "{Detail}");

	for Name in ["coverage", "route", "reverse", "parity", "tests"] {
		assert_eq!(
			Check_Of(&Value, Name).get("ok").and_then(Value::as_bool),
			Some(true),
			"check {Name} should pass"
		);
	}

	assert!(Dir.join("Selfcheck.json").is_file());
}

/// Proves an empty directory fails every check, returns `ok: false` and still
/// writes `Selfcheck.json`; the bounded `tests` gate skips under the nested
/// test run and reports a passing detail.
#[test]
fn Selfcheck_Fails_And_Still_Writes_Report_When_Inputs_Are_Missing() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Empty");

	std::fs::create_dir_all(&Dir).expect("create empty dir");

	let Value = Selfcheck::Fn(&Dir).expect("selfcheck writes report");

	assert_eq!(Value.get("ok").and_then(Value::as_bool), Some(false));

	for Name in [
		"coverage",
		"route_state",
		"reverse",
		"reverse_determinism",
		"parity",
		"parity_determinism",
		"naming",
		"fixture_round_trip",
		"fixture_determinism",
		"policy",
		"receipts",
	] {
		assert_eq!(
			Check_Of(&Value, Name).get("ok").and_then(Value::as_bool),
			Some(false),
			"check {Name} must fail on missing inputs"
		);
	}

	let Tests = Check_Of(&Value, "tests");

	assert_eq!(Tests.get("ok").and_then(Value::as_bool), Some(true));

	assert!(
		Tests
			.get("detail")
			.and_then(Value::as_str)
			.unwrap_or("")
			.contains("skipped"),
		"nested tests gate must report skipped: {Tests}"
	);

	assert_eq!(
		JSON::Read::Fn(&Dir.join("Selfcheck.json"))
			.expect("Selfcheck.json parses"),
		Value
	);
}

/// Proves an emitted identifier absent from the schema/dictionary fails only
/// the `naming` check while the rest of the sweep still reports.
#[test]
fn Selfcheck_Fails_Naming_When_Emitted_Identifier_Is_Invented() {
	let (_Root, _Editor, Dir) = Tree();

	JSON::Write::Fn(&Dir.join("Policy.json"), &json!({ "surfaces": [] }))
		.expect("write Policy.json");

	let Generated = Dir.join("Generated").join("Water");

	std::fs::create_dir_all(&Generated).expect("create Generated/Water");

	JSON::Write::Fn(
		&Generated.join("ILanguageFeaturesService.json"),
		&json!({
			"inventedProvider": "VSCodeAPI/languages/registerInventedProvider"
		}),
	)
	.expect("write invented Generated/Water map");

	let Value = Selfcheck::Fn(&Dir).expect("selfcheck writes report");

	assert_eq!(Value.get("ok").and_then(Value::as_bool), Some(false));

	let Naming = Check_Of(&Value, "naming");

	assert_eq!(Naming.get("ok").and_then(Value::as_bool), Some(false));

	let Detail =
		Naming.get("detail").and_then(Value::as_str).expect("naming detail");

	assert!(Detail.contains("Naming gate refused"), "{Detail}");

	assert!(Detail.contains("inventedProvider"), "{Detail}");

	for Name in [
		"coverage",
		"route_state",
		"reverse",
		"reverse_determinism",
		"parity",
		"parity_determinism",
		"fixture_round_trip",
		"fixture_determinism",
		"policy",
		"receipts",
		"tests",
	] {
		assert_eq!(
			Check_Of(&Value, Name).get("ok").and_then(Value::as_bool),
			Some(true),
			"check {Name} should pass"
		);
	}

	assert!(Dir.join("Selfcheck.json").is_file());
}

/// Proves generated code emits the fixture variants' exact provider methods
/// verbatim and never their drifted spellings.
#[test]
fn Generated_Emits_Exact_Protocol_Methods() {
	let (_Root, Editor, Dir) = Tree();

	Flow::Fn(&Editor, &Dir, 3).expect("flow");

	let Snippet = std::fs::read_to_string(
		Dir.join("Generated").join("Water").join("ILanguageFeaturesService.rs"),
	)
	.expect("generated Rust missing");

	for Method in [
		"$provideWorkspaceSymbols",
		"$provideDocumentSemanticTokens",
		"$resolveRenameLocation",
		"$provideInlineCompletions",
	] {
		assert!(
			Snippet.contains(&format!("\"{Method}\"")),
			"generated snippet missing exact method {Method}"
		);
	}

	for Drifted in [
		"$provideLinkedEditingRange",
		"$provideWorkspaceSymbol",
		"$provideSemanticTokens",
		"$provideRename",
		"$provideInlineCompletion",
		"$provideInlineCompletionItems",
	] {
		assert!(
			!Snippet.contains(&format!("\"{Drifted}\"")),
			"generated snippet contains drifted method {Drifted}"
		);
	}
}

/// Proves the incremental revision record resumes on an unchanged tree and
/// reports added surfaces when the stored revision is missing one.
#[test]
fn Revision_Resumes_And_Diffs_Surfaces() {
	let (_Root, Editor, Dir) = Tree();

	Flow::Fn(&Editor, &Dir, 3).expect("first flow");

	let Latest = Dir.join("revisions/Latest.json");

	assert!(Latest.is_file(), "revision record missing");

	let First = JSON::Read::Fn(&Latest).expect("revision parses");

	let Second = Flow::Fn(&Editor, &Dir, 3).expect("second flow");

	assert_eq!(
		Second.pointer("/revision/resumed").and_then(Value::as_bool),
		Some(true),
		"unchanged tree must resume from the last revision"
	);

	assert_eq!(
		Second.pointer("/revision/fileSha").and_then(Value::as_str),
		Some(
			First
				.get("fileSha")
				.and_then(Value::as_str)
				.expect("fileSha")
				.to_string()
				.as_str()
		)
	);

	let Mutated = JSON::Read::Fn(&Latest).expect("revision parses");

	let mut Map = Mutated.get("surfaces").cloned().expect("surfaces");

	Map.as_object_mut()
		.expect("surfaces object")
		.remove("VSCodeAPI/languages/registerHoverProvider");

	JSON::Write::Fn(
		&Latest,
		&json!({
			"fileSha": Mutated.get("fileSha").cloned().unwrap_or_default(),
			"modelRevision": Mutated.get("modelRevision").cloned().unwrap_or_default(),
			"parserVersion": Mutated.get("parserVersion").cloned().unwrap_or_default(),
			"surfaces": Map,
		}),
	)
	.expect("write mutated revision");

	let Check = Flow::Revision::Check(&Editor, &Dir).expect("revision check");

	assert!(
		Check
			.get("added")
			.and_then(Value::as_array)
			.expect("added array")
			.iter()
			.any(|Item| {
				Item.as_str()
					== Some("VSCodeAPI/languages/registerHoverProvider")
			}),
		"removed surface must appear as added: {Check}"
	);

	assert_eq!(
		Check.get("resumed").and_then(Value::as_bool),
		Some(false),
		"different surface map is not a resume"
	);
}

/// Proves generated goals contain flow, coverage and parity numbers without
/// file pointers.
#[test]
fn Docs_Generates_Numbers_Without_Pointers() {
	let (_Root, Editor, Dir) = Tree();

	Flow::Fn(&Editor, &Dir, 3).expect("flow");

	let DocsDir = Dir.join("docs");

	let Value = Flow::Docs::Fn(&Dir, &DocsDir).expect("docs");

	let Text = Value.get("text").and_then(Value::as_str).expect("text");

	assert!(DocsDir.join("GOALS.md").is_file());

	assert!(Text.contains("declared: 30"), "{Text}");

	assert!(Text.contains("observed: 2"), "{Text}");

	assert!(Text.contains("match: 2"), "{Text}");

	assert!(Text.contains("unexercised: 13"), "{Text}");

	assert!(!Text.contains(".json"), "no file pointers: {Text}");

	assert!(
		!Text.contains(&Dir.display().to_string()),
		"no absolute paths: {Text}"
	);

	assert_eq!(
		JSON::Read::Fn(&DocsDir.join("GOALS.md")).ok().and_then(|_| Some(())),
		None,
		"GOALS.md is Markdown, not JSON"
	);
}
