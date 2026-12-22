//! # Surface::Test::Surface: schema-driven surface contract
//!
//! ## Contract
//!
//! - Proves exact schema-derived field keys and `VSCodeAPI/languages/<method>`
//!   values for the `ProviderType` -> `ILanguageFeaturesService` map,
//!   schema-derived artifact and function names (`ILanguageFeaturesService`),
//!   and explicit omission of variants without a schema field.
//! - Proves `Gate` accepts valid schema names and refuses an invented map key,
//!   surface method or artifact name (`Naming gate refused`).
//! - Proves `Fn` refuses a mapped variant whose schema field is missing
//!   (`hoverProvider`) and resolves all 32 mapped variants on the real repo.
//! - `MUST` fail when a key or method is not verbatim in the parsed VS Code
//!   schema or an artifact is named by hand (mechanism: `assert!` /
//!   `assert_eq!` panics).
//!
//! ## Limits
//!
//! - TypeScript schema fixtures are generated at test time by `Schema::Fixture`
//!   from the parsed VS Code schema; no hand-written TS fixture is checked in.
//! - `Test/Fixtures/ProviderType.rs` is a checked-in hand-written fixture used
//!   for the temporary tree; the real-repo test reads `Element/Common` and
//!   `Element/Mountain` under the Land root.
//! - Tests write only under temporary directories and do not modify the repo.
//!
//! Test harness: cohesive fixtures and cases whose split would disturb fixture
//! behaviour.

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

use bbtree::unsync::BBTreeMap;
use tempfile::TempDir;
use ::Schema::{
	Fixture,
	Schema::{self, Model},
};
use Hosted::JSON;
use ::Surface::Surface;

/// The Land root above the `Surface` crate.
fn Repo() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..") }

/// Path to the checked-in `ProviderType.rs` fixture.
fn ProviderType_Fixture() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("Test/Fixtures/ProviderType.rs")
}

/// Parses the real vendored VS Code schema into a model.
///
/// # Panics
///
/// Panics when the real schema files cannot be parsed.
fn Real_Model() -> Model {
	let Repo = Repo();

	let Features = Repo.join(concat!(
		"Dependency/Microsoft/Dependency/Editor/src/vs/editor/",
		"common/services/languageFeatures.ts"
	));

	let ExtHost = Repo.join(concat!(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/",
		"api/common/extHost.api.impl.ts"
	));

	Schema::Parse::Fn(&Features, &ExtHost).expect("real schema parses")
}

/// Builds a temporary Land-shaped tree: `Element/Common` with the fixture
/// ProviderType and the vendored-Editor-shaped schema paths populated with
/// TypeScript fixtures generated from `Model` by `Schema::Fixture`.
///
/// # Panics
///
/// Panics when temporary directories or fixture files cannot be created or
/// copied.
fn Tree(Model:&Model) -> (TempDir, PathBuf, PathBuf, PathBuf) {
	let Root = tempfile::tempdir().expect("temp dir");

	let Common = Root.path().join("Element/Common");

	let Dto = Common
		.join("Configuration")
		.join("Source")
		.join("LanguageFeature")
		.join("DTO");

	std::fs::create_dir_all(&Dto).expect("create DTO dir");

	std::fs::copy(ProviderType_Fixture(), Dto.join("ProviderType.rs"))
		.expect("copy ProviderType fixture");

	let Editor = Root
		.path()
		.join("Dependency")
		.join("Microsoft")
		.join("Dependency")
		.join("Editor")
		.join("src");

	let FeaturesDir =
		Editor.join("vs").join("editor").join("common").join("services");

	std::fs::create_dir_all(&FeaturesDir).expect("create features dir");

	let ExtHostDir =
		Editor.join("vs").join("workbench").join("api").join("common");

	std::fs::create_dir_all(&ExtHostDir).expect("create extHost dir");

	let Staging = Root.path().join("GeneratedSchema");

	Fixture::Fn(Model, &Staging).expect("schema fixture generated");

	std::fs::copy(
		Staging.join("languageFeatures.ts"),
		FeaturesDir.join("languageFeatures.ts"),
	)
	.expect("copy generated languageFeatures fixture");

	std::fs::copy(
		Staging.join("extHost.api.impl.ts"),
		ExtHostDir.join("extHost.api.impl.ts"),
	)
	.expect("copy generated extHost fixture");

	std::fs::copy(
		Repo().join(concat!(
			"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/",
			"api/common/extHost.protocol.ts"
		)),
		ExtHostDir.join("extHost.protocol.ts"),
	)
	.expect("copy extHost.protocol.ts fixture");

	let Mountain = Root.path().join("Element/Mountain");

	std::fs::create_dir_all(&Mountain).expect("create Mountain dir");

	let WaterDir = Root.path().join("Water");

	(Root, Common, Mountain, WaterDir)
}

/// Asserts the fixture ProviderType derives 14 exact map entries and
/// `ILanguageFeaturesService.rs`/`.json` with omitted variants absent.
#[test]
fn Fn_Derives_Exact_Names() {
	let Model = Real_Model();

	let (_Root, Common, Mountain, WaterDir) = Tree(&Model);

	assert_eq!(
		Surface::Fn(&Common, &Mountain, &WaterDir).expect("surface generated"),
		14
	);

	let JSON = WaterDir
		.join("Generated")
		.join("Water")
		.join("ILanguageFeaturesService.json");

	assert!(JSON.is_file(), "schema-derived artifact JSON missing");

	let Value = JSON::Read::Fn(&JSON).expect("generated JSON parses");

	let Object = Value.as_object().expect("generated map is an object");

	assert_eq!(Object.len(), 14);

	for (Key, SurfacePath) in [
		(
			"completionProvider",
			"VSCodeAPI/languages/registerCompletionItemProvider",
		),
		("hoverProvider", "VSCodeAPI/languages/registerHoverProvider"),
		(
			"definitionProvider",
			"VSCodeAPI/languages/registerDefinitionProvider",
		),
		(
			"typeDefinitionProvider",
			"VSCodeAPI/languages/registerTypeDefinitionProvider",
		),
		(
			"implementationProvider",
			"VSCodeAPI/languages/registerImplementationProvider",
		),
		("referenceProvider", "VSCodeAPI/languages/registerReferenceProvider"),
		(
			"codeActionProvider",
			"VSCodeAPI/languages/registerCodeActionsProvider",
		),
		(
			"documentFormattingEditProvider",
			"VSCodeAPI/languages/registerDocumentFormattingEditProvider",
		),
		("linkProvider", "VSCodeAPI/languages/registerDocumentLinkProvider"),
		(
			"inlayHintsProvider",
			"VSCodeAPI/languages/registerInlayHintsProvider",
		),
		(
			"documentSemanticTokensProvider",
			"VSCodeAPI/languages/registerDocumentSemanticTokensProvider",
		),
		("colorProvider", "VSCodeAPI/languages/registerColorProvider"),
		(
			"documentDropEditProvider",
			"VSCodeAPI/languages/registerDocumentDropEditProvider",
		),
		(
			"inlineCompletionsProvider",
			"VSCodeAPI/languages/registerInlineCompletionItemProvider",
		),
	] {
		assert_eq!(
			Object.get(Key).and_then(|Value| Value.as_str()),

			Some(SurfacePath),

			"wrong surface for field {Key}"
		);
	}

	for Key in [
		"Hover",

		"Completion",

		"hover",

		"CallHierarchy",

		"WorkspaceSymbol",

		"FileDecoration",

		"FeatureSurface",
	] {
		assert!(!Object.contains_key(Key), "unexpected non-schema key {Key}");
	}

	let Snippet = std::fs::read_to_string(
		WaterDir
			.join("Generated")
			.join("Water")
			.join("ILanguageFeaturesService.rs"),
	)
	.expect("generated Rust missing");

	assert!(Snippet.contains("pub fn ILanguageFeaturesService"));

	for Needle in [
		"Enum :: Hover",

		"VSCodeAPI/languages/registerHoverProvider",

		"Enum :: Completion",

		"VSCodeAPI/languages/registerCompletionItemProvider",

		"Enum :: CodeAction",

		"VSCodeAPI/languages/registerCodeActionsProvider",

		"Enum :: InlineCompletion",

		"VSCodeAPI/languages/registerInlineCompletionItemProvider",

		"Enum :: DocumentLink",

		"VSCodeAPI/languages/registerDocumentLinkProvider",

		"$provideInlineCompletions",

		"$provideDocumentSemanticTokens",

		"$provideWorkspaceSymbols",

		"$resolveRenameLocation",

		"_ => None",
	] {
		assert!(Snippet.contains(Needle), "generated snippet missing {Needle}");
	}

	for Omitted in ["FileDecoration"] {
		assert!(
			!Snippet.contains(Omitted),

			"variant without a schema field must be omitted: {Omitted}"
		);
	}
}

/// Asserts the naming gate passes valid schema names and refuses an invented
/// key, method and artifact name.
#[test]
fn Gate_Refuses_Invented_Name() {

	let Model = Real_Model();

	let Dir = tempfile::tempdir().expect("temp dir");

	Fixture::Fn(&Model, Dir.path()).expect("schema fixture generated");

	let Generated = Schema::Parse::Fn(
		&Dir.path().join("languageFeatures.ts"),

		&Dir.path().join("extHost.api.impl.ts"),
	)
	.expect("generated fixture schema parses");

	assert_eq!(Generated, Model);

	let mut Map = BBTreeMap::new();

	Map.insert(
		"hoverProvider".to_string(),

		"VSCodeAPI/languages/registerHoverProvider".to_string(),
	);

	Surface::Gate(&Map, &Generated, "ILanguageFeaturesService")
		.expect("valid schema names pass");

	let mut Bad = Map.clone();

	Bad.insert(
		"inventedProvider".to_string(),

		"VSCodeAPI/languages/registerInventedProvider".to_string(),
	);

	let Error = Surface::Gate(&Bad, &Generated, "ILanguageFeaturesService")
		.expect_err("invented names must be refused");

	assert!(Error.contains("Naming gate refused"), "{Error}");

	assert!(Error.contains("inventedProvider"), "{Error}");

	assert!(Error.contains("registerInventedProvider"), "{Error}");

	let Error = Surface::Gate(&Map, &Generated, "FeatureSurface")
		.expect_err("invented artifact name must be refused");

	assert!(Error.contains("FeatureSurface"), "{Error}");
}

/// Asserts the five previously drifted provider methods are exact
/// `ExtHostLanguageFeaturesShape` methods and drifted spellings are refused.
#[test]
fn Protocol_Gate_Requires_Exact_Methods() {

	let Repo = Repo();

	let ProtocolPath = Repo.join(concat!(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/",

		"api/common/extHost.protocol.ts"
	));

	let Text =
		std::fs::read_to_string(&ProtocolPath).expect("protocol readable");

	let Inventory =
		::Schema::Schema::Inventory::Parse::Protocol(&Text, &ProtocolPath)
			.expect("protocol parses");

	let Shape_Methods = &Inventory.Shape_Methods;

	for (Variant, Method) in [
		("LinkedEditingRange", "$provideLinkedEditingRanges"),

		("WorkspaceSymbol", "$provideWorkspaceSymbols"),

		("SemanticTokens", "$provideDocumentSemanticTokens"),

		("InlineCompletion", "$provideInlineCompletions"),
	] {
		assert_eq!(
			Surface::Provide_Methods()
				.iter()
				.find(|(Name, _)| *Name == Variant)
				.map(|(_, Method)| *Method),

			Some(Method),

			"wrong method for {Variant}"
		);
	}

	assert_eq!(
		Surface::Prepare_Methods()
			.iter()
			.find(|(Name, _)| *Name == "PrepareRename")
			.map(|(_, Method)| *Method),

		Some("$resolveRenameLocation")
	);

	Surface::Gate_Protocol(
		&{
			let Eliminated:BBTreeMap<String, String> =
				Surface::Provide_Methods()
					.iter()
					.map(|(Variant, Method)| {
						((*Variant).to_string(), (*Method).to_string())
					})
					.collect();

			Eliminated
		},

		Shape_Methods,

		"ExtHostLanguageFeaturesShape",
	)
	.expect("exact provide methods pass");

	Surface::Gate_Protocol(
		&{
			let Eliminated:BBTreeMap<String, String> =
				Surface::Prepare_Methods()
					.iter()
					.map(|(Operation, Method)| {
						((*Operation).to_string(), (*Method).to_string())
					})
					.collect();

			Eliminated
		},

		Shape_Methods,

		"ExtHostLanguageFeaturesShape",
	)
	.expect("exact prepare methods pass");

	for (Key, Method) in [
		("LinkedEditingRange", "$provideLinkedEditingRange"),

		("WorkspaceSymbol", "$provideWorkspaceSymbol"),

		("SemanticTokens", "$provideSemanticTokens"),

		("Rename", "$provideRename"),

		("InlineCompletion", "$provideInlineCompletion"),

		("InlineCompletion", "$provideInlineCompletionItems"),

		("PrepareRename", "$provideRename"),
	] {
		let mut Bad = BBTreeMap::new();

		Bad.insert(Key.to_string(), Method.to_string());

		let Error = Surface::Gate_Protocol(
			&Bad,

			Shape_Methods,

			"ExtHostLanguageFeaturesShape",
		)
		.expect_err("drifted method must be refused");

		assert!(Error.contains("Naming gate refused"), "{Error}");

		assert!(Error.contains(Method), "{Error}");
	}
}

/// Asserts a mapped variant whose schema field is missing is refused with the
/// field name.
#[test]
fn Fn_Refuses_Missing_Schema_Field() {

	let Model = Fixture::Without_Field(&Real_Model(), "hoverProvider");

	let (_Root, Common, Mountain, WaterDir) = Tree(&Model);

	let Error = Surface::Fn(&Common, &Mountain, &WaterDir)
		.expect_err("mapped variant without a schema field must be refused");

	assert!(Error.contains("hoverProvider"), "{Error}");
}

/// Asserts all 32 mapped variants resolve and pass the gate on the real repo.
#[test]
fn Real_Repo_Derives_All_Mapped_Variants() {

	let Repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");

	let Features = Repo.join(
		"Dependency/Microsoft/Dependency/Editor/src/vs/editor/common/services/\
		 languageFeatures.ts",
	);

	let ExtHost = Repo.join(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/\
		 extHost.api.impl.ts",
	);

	let Model = ::Schema::Schema::Parse::Fn(&Features, &ExtHost)
		.expect("real schema parses");

	let Variants:Vec<String> = Surface::Variant_Fields()
		.iter()
		.map(|(Variant, _)| (*Variant).to_string())
		.collect();

	let Map = Surface::Map_Of(&Model, &Variants)
		.expect("all mapped variants resolve");

	assert_eq!(Map.len(), 32);

	for (Field, SurfacePath) in [
		(
			"documentRangeSemanticTokensProvider",

			"VSCodeAPI/languages/registerDocumentRangeSemanticTokensProvider",
		),

		(
			"newSymbolNamesProvider",

			"VSCodeAPI/languages/registerNewSymbolNamesProvider",
		),

		(
			"structuralDiffProvider",

			"VSCodeAPI/languages/registerStructuralDiffProvider",
		),
	] {
		assert_eq!(
			Map.get(Field).map(String::as_str),

			Some(SurfacePath),

			"missing mapped schema field {Field}"
		);
	}

	Surface::Gate(&Map, &Model, "ILanguageFeaturesService")
		.expect("gate passes on real schema");

	let Dir = tempfile::tempdir().expect("temp dir");

	assert_eq!(
		Surface::Fn(
			&Repo.join("Element/Common"),

			&Repo.join("Element/Mountain"),

			Dir.path(),
		)
		.expect("real surface generated"),

		32
	);

	assert!(
		Dir.path()
			.join("Generated")
			.join("Water")
			.join("ILanguageFeaturesService.json")
			.is_file()
	);
}
