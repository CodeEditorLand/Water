//! # Core::Test::Surface: surface identity owner contract
//!
//! ## Contract
//!
//! - Fixture `Model()` feeds tests for `Declared`/`Callable`/`Fields`/`API`/
//!   `Declared_All`/`Symbols`, dictionary extraction and validation, aliases
//!   and unions, exact schema-first normalization, `Gate`/`Gate_All` refusals,
//!   deterministic declared-left-join rows (`Join::Plain`, `Join::Model`) and
//!   metadata kind mapping.
//! - Observed `Coverage.json` surfaces (`ExtHostRPC/MainThreadChatAgentsShape2`
//!   and `VSCodeAPI/comments/createCommentController`) augment
//!   `Dictionary::Augment` and `Surface::Table` deterministically while bare
//!   schema symbols (`registerHoverProvider`) are pruned and ignored.
//! - `MUST` fail when ordering is non-deterministic, a declared row or
//!   unmatched observed row is dropped, or an alias/gate classification is
//!   wrong (mechanism: `assert_eq!`/`assert!` panics).
//!
//! ## Limits
//!
//! - Tests the in-memory `Core::Surface` functions only; no file I/O or build
//!   is exercised.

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

use bbtree::unsync::BBTreeSet;
use serde_json::json;
use ::Core::{
	Input,
	Join,
	Surface::{self, Kind},
};
use ::Schema::Schema::{API, Field, Interface, Method, Model};

/// Builds the fixture schema model used by every test.
fn Model() -> Model {
	Model {
		Interfaces:vec![Interface {
			Name:"ILanguageFeaturesService".into(),

			Fields:vec![
				Field {
					Name:"hoverProvider".into(),

					Type:"LanguageFeatureRegistry<HoverProvider>".into(),

					Readonly:true,
				},
				Field {
					Name:"completionProvider".into(),

					Type:"LanguageFeatureRegistry<CompletionItemProvider>"
						.into(),

					Readonly:true,
				},
			],

			Methods:vec![Method {
				Name:"setNotebookTypeResolver".into(),

				Namespace:"ILanguageFeaturesService".into(),

				Signature:"setNotebookTypeResolver(resolver: \
				           NotebookInfoResolver | undefined): void"
					.into(),

				Target:Vec::new(),
			}],
		}],

		Methods:vec![Method {
			Name:"registerHoverProvider".into(),

			Namespace:"languages".into(),

			Signature:"registerHoverProvider(selector: DocumentSelector, \
			           provider: HoverProvider): Disposable"
				.into(),

			Target:vec!["registerHoverProvider".into()],
		}],

		API:vec![API::Struct {
			Namespace:"window".into(),

			Name:"showInformationMessage".into(),

			Params:Vec::new(),

			Returns:"Thenable<string | undefined>".into(),
		}],

		Types:Default::default(),
	}
}

/// Checks the exact declared, callable, field, API and symbol sets.
#[test]
fn Declared_Callable_Fields_And_API_Are_Exact() {

	let Model = Model();

	let Declared = Surface::Declared(&Model);

	assert_eq!(
		Declared.iter().cloned().collect::<Vec<_>>(),

		vec![
			"completionProvider",

			"hoverProvider",

			"registerHoverProvider",

			"setNotebookTypeResolver"
		]
	);

	assert_eq!(
		Surface::Callable(&Model).iter().cloned().collect::<Vec<_>>(),

		vec!["registerHoverProvider", "setNotebookTypeResolver"]
	);

	assert_eq!(
		Surface::Fields(&Model).iter().cloned().collect::<Vec<_>>(),

		vec!["completionProvider", "hoverProvider"]
	);

	assert_eq!(
		Surface::API(&Model).iter().cloned().collect::<Vec<_>>(),

		vec!["window.showInformationMessage"]
	);

	assert!(
		Surface::Declared_All(&Model).contains("window.showInformationMessage")
	);

	assert!(
		Surface::Symbols(&Model).contains("ILanguageFeaturesService"),

		"symbols include interface names"
	);

	assert!(
		Surface::Symbols(&Model).contains("registerHoverProvider"),

		"symbols include method targets"
	);
}

/// Checks dictionary deduplication, empty-name skipping and refusal texts.
#[test]
fn Dictionary_Extracts_Deduplicates_And_Validates() {

	let Value = json!({
		"surfaces": [
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/fetchTasks",
			"",
			"VSCodeAPI/languages/registerHoverProvider"
		]
	});

	assert_eq!(
		Surface::Dictionary(&Value).iter().cloned().collect::<Vec<_>>(),

		vec![
			"VSCodeAPI/languages/registerHoverProvider",

			"VSCodeAPI/tasks/fetchTasks"
		]
	);

	let Missing = Surface::Dictionary_Checked(&json!({}))
		.expect_err("missing surfaces array must refuse");

	assert!(Missing.contains("missing `surfaces` array"), "{Missing}");

	let Non_String = Surface::Dictionary_Checked(&json!({ "surfaces": [1] }))
		.expect_err("non-string entry must refuse");

	assert!(Non_String.contains("not a string"), "{Non_String}");
}

/// Checks that aliases exclude callable paths and keep fields, and that the
/// union variants differ on aliases.
#[test]
fn Aliases_Exclude_Callable_Paths_But_Not_Fields() {

	let Model = Model();

	let Dictionary:BBTreeSet<String> = BBTreeSet::from([
		"VSCodeAPI/languages/registerHoverProvider".to_string(),

		"VSCodeAPI/languages/hoverProvider".to_string(),

		"VSCodeAPI/tasks/fetchTasks".to_string(),

		"registerHoverProvider".to_string(),
	]);

	let Aliases = Surface::Aliases(&Model, &Dictionary);

	assert_eq!(
		Aliases.iter().cloned().collect::<Vec<_>>(),

		vec!["VSCodeAPI/languages/registerHoverProvider"]
	);

	let Union = Surface::Union_Declared(&Model, &Dictionary);

	assert!(!Union.contains("VSCodeAPI/languages/registerHoverProvider"));

	assert!(Union.contains("VSCodeAPI/languages/hoverProvider"));

	assert!(Union.contains("VSCodeAPI/tasks/fetchTasks"));

	assert_eq!(Union.len(), 6);

	let All = Surface::Union_Declared_All(&Model, &Dictionary);

	assert!(All.contains("VSCodeAPI/languages/registerHoverProvider"));

	assert_eq!(All.len(), 7);
}

/// Checks exact normalization, schema-first preference and unmatched `None`.
#[test]
fn Normalize_Is_Exact_And_Schema_First() {

	let Schema:BBTreeSet<String> =
		BBTreeSet::from(["registerHoverProvider".to_string()]);

	let Dictionary:BBTreeSet<String> = BBTreeSet::from([
		"VSCodeAPI/languages/registerHoverProvider".to_string(),

		"VSCodeAPI/tasks/fetchTasks".to_string(),

		"fetchTasks".to_string(),
	]);

	assert_eq!(
		Surface::Normalize_Preferred(
			"VSCodeAPI/languages/registerHoverProvider",

			&Schema,

			&Dictionary
		),

		Some("registerHoverProvider".to_string())
	);

	assert_eq!(
		Surface::Normalize_Preferred(
			"VSCodeAPI/tasks/fetchTasks",

			&Schema,

			&Dictionary
		),

		Some("VSCodeAPI/tasks/fetchTasks".to_string())
	);

	assert_eq!(
		Surface::Normalize_Preferred("Other/fetchTasks", &Schema, &Dictionary),

		Some("fetchTasks".to_string())
	);

	assert_eq!(
		Surface::Normalize(
			"VSCodeAPI/languages/registerhoverprovider",

			&Schema
		),

		None
	);

	assert_eq!(
		Surface::Normalize(
			"VSCodeAPI/languages/registerHoverProviderExtra",

			&Schema
		),

		None
	);
}

/// Checks `Gate`/`Gate_All` acceptance and refusal messages.
#[test]
fn Gate_Accepts_Known_Identifiers_And_Refuses_Invalid_Ones() {

	let Model = Model();

	let Dictionary:BBTreeSet<String> = BBTreeSet::from([
		"fetchTasks".to_string(),

		"VSCodeAPI/tasks/fetchTasks".to_string(),
	]);

	Surface::Gate("registerHoverProvider", &Model, &Dictionary)
		.expect("schema identifier passes");

	Surface::Gate("fetchTasks", &Model, &Dictionary)
		.expect("dictionary identifier passes");

	let Unknown = Surface::Gate("notInSchema", &Model, &Dictionary)
		.expect_err("unknown identifier must refuse");

	assert!(Unknown.contains("not a declared surface"), "{Unknown}");

	let Invalid =
		Surface::Gate("VSCodeAPI/tasks/fetchTasks", &Model, &Dictionary)
			.expect_err("path is not a Rust identifier");

	assert!(Invalid.contains("not a valid Rust identifier"), "{Invalid}");

	let Set:BBTreeSet<String> = BBTreeSet::from([
		"registerHoverProvider".to_string(),

		"notInSchema".to_string(),

		"hover-provider".to_string(),
	]);

	let Error = Surface::Gate_All(&Set, &Model, &Dictionary)
		.expect_err("gate must collect every violation");

	assert!(Error.contains("Naming gate refused"), "{Error}");

	assert!(Error.contains("notInSchema"), "{Error}");

	assert!(Error.contains("hover-provider"), "{Error}");
}

/// Checks deterministic sorted left-join rows and metadata kind mapping.
#[test]
fn LeftJoin_Is_Deterministic_And_Keeps_Both_Sides() {

	let Declared:BBTreeSet<String> = BBTreeSet::from([
		"hoverProvider".to_string(),

		"registerHoverProvider".to_string(),
	]);

	let Observed:BBTreeSet<String> = BBTreeSet::from([
		"registerHoverProvider".to_string(),

		"VSCodeAPI/tasks/fetchTasks".to_string(),
	]);

	let Rows = Join::Plain::Fn(&Declared, &Observed);

	assert_eq!(
		Rows.iter().map(|Row| Row.Surface.as_str()).collect::<Vec<_>>(),

		vec![
			"VSCodeAPI/tasks/fetchTasks",

			"hoverProvider",

			"registerHoverProvider"
		],

		"rows must be sorted by surface and keep both sides"
	);

	assert_eq!(
		Rows,

		Join::Plain::Fn(&Declared, &Observed),

		"repeated joins must be byte-identical"
	);

	let Unmatched = &Rows[0];

	assert!(!Unmatched.Declared);

	assert!(Unmatched.Observed);

	assert_eq!(Unmatched.Namespace, "VSCodeAPI/tasks");

	assert_eq!(Unmatched.Name, "fetchTasks");

	let Declared_Only = &Rows[1];

	assert!(Declared_Only.Declared);

	assert!(!Declared_Only.Observed);

	let Matched = &Rows[2];

	assert!(Matched.Declared);

	assert!(Matched.Observed);

	for Row in Rows.iter() {
		assert!(Row.Tile.is_none());
	}

	let Model = Model();

	let Of = Join::Model::Fn(&Model, &Declared, &Observed);

	let Hover = Of
		.iter()
		.find(|Row| Row.Surface == "hoverProvider")
		.expect("hover row");

	assert_eq!(Hover.Kind, Kind::Field);

	assert_eq!(Hover.Namespace, "ILanguageFeaturesService");

	assert_eq!(Hover.Name, "hoverProvider");

	let Register = Of
		.iter()
		.find(|Row| Row.Surface == "registerHoverProvider")
		.expect("register row");

	assert_eq!(Register.Kind, Kind::Callable);

	assert_eq!(Register.Namespace, "languages");
}

/// Writes `Schema.json` and `Dictionary.json` for the shared table tests.
fn Table_Dir(Dictionary:&BBTreeSet<String>) -> tempfile::TempDir {

	let Dir = tempfile::tempdir().expect("temp dir");

	Hosted::JSON::Write(&Dir.path().join("Schema.json"), &Model())
		.expect("write Schema.json");

	let Surfaces:Vec<String> = Dictionary.iter().cloned().collect();

	Hosted::JSON::Write(
		&Dir.path().join("Dictionary.json"),

		&json!({ "surfaces": Surfaces }),
	)
	.expect("write Dictionary.json");

	Dir
}

/// Checks deterministic sorted rows, declared/observed flags and dictionary
/// alias resolution for callables and fields.
#[test]
fn Rows_Are_Deterministic_And_Resolve_Aliases() {

	let Model = Model();

	let Dictionary:BBTreeSet<String> = BBTreeSet::from([
		"VSCodeAPI/languages/registerHoverProvider".to_string(),

		"VSCodeAPI/languages/hoverProvider".to_string(),

		"VSCodeAPI/tasks/fetchTasks".to_string(),
	]);

	let Rows = Surface::Rows::Fn(&Model, &Dictionary);

	assert_eq!(Rows, Surface::Rows::Fn(&Model, &Dictionary));

	let Ids:Vec<&str> = Rows.iter().map(|Row| Row.Id.as_str()).collect();

	let mut Sorted = Ids.clone();

	Sorted.sort();

	assert_eq!(Ids, Sorted, "rows must be sorted by Id");

	assert_eq!(
		Ids.len(),

		Ids.iter().collect::<BBTreeSet<_>>().len(),

		"each exact Id must appear once"
	);

	let Alias = Rows
		.iter()
		.find(|Row| Row.Id == "VSCodeAPI/languages/registerHoverProvider")
		.expect("alias row");

	assert_eq!(Alias.Surface, "registerHoverProvider");

	assert_eq!(Alias.Kind, Kind::Callable);

	assert_eq!(Alias.Namespace, "VSCodeAPI/languages");

	assert_eq!(Alias.Name, "registerHoverProvider");

	assert!(!Alias.Declared);

	assert!(Alias.Observed);

	let Field = Rows
		.iter()
		.find(|Row| Row.Id == "VSCodeAPI/languages/hoverProvider")
		.expect("field path row");

	assert_eq!(Field.Surface, "VSCodeAPI/languages/hoverProvider");

	assert_eq!(Field.Kind, Kind::Field);

	assert_eq!(Field.Name, "hoverProvider");

	assert!(!Field.Declared);

	assert!(Field.Observed);

	let Unknown = Rows
		.iter()
		.find(|Row| Row.Id == "VSCodeAPI/tasks/fetchTasks")
		.expect("unknown path row");

	assert_eq!(Unknown.Surface, "VSCodeAPI/tasks/fetchTasks");

	assert_eq!(Unknown.Kind, Kind::Callable);

	assert_eq!(Unknown.Namespace, "VSCodeAPI/tasks");

	assert_eq!(Unknown.Name, "fetchTasks");

	let Callable = Rows
		.iter()
		.find(|Row| Row.Id == "registerHoverProvider")
		.expect("declared callable row");

	assert_eq!(Callable.Surface, "registerHoverProvider");

	assert!(Callable.Declared);

	assert!(!Callable.Observed);

	let API = Rows
		.iter()
		.find(|Row| Row.Id == "window.showInformationMessage")
		.expect("API row");

	assert_eq!(API.Kind, Kind::Callable);

	assert_eq!(API.Namespace, "window");

	assert!(API.Declared);
}

/// Checks that the shared table writes byte-identical JSON, Rust and
/// TypeScript artifacts across repeated runs and that JSON rows round-trip
/// through `Load::Fn`.
#[test]
fn Table_Writes_Deterministic_JSON_Rust_And_TypeScript() {

	let Dictionary:BBTreeSet<String> = BBTreeSet::from([
		"VSCodeAPI/languages/registerHoverProvider".to_string(),

		"VSCodeAPI/tasks/fetchTasks".to_string(),
	]);

	let Dir = Table_Dir(&Dictionary);

	let Count = Surface::Table::Fn(Dir.path()).expect("table");

	let JSON_First =
		std::fs::read_to_string(Dir.path().join("SurfaceTable.json"))
			.expect("read SurfaceTable.json");

	let Rs_First = std::fs::read_to_string(Dir.path().join("SurfaceTable.rs"))
		.expect("read SurfaceTable.rs");

	let Ts_First = std::fs::read_to_string(Dir.path().join("SurfaceTable.ts"))
		.expect("read SurfaceTable.ts");

	assert_eq!(Count, Surface::Rows::Fn(&Model(), &Dictionary).len());

	let Value:serde_json::Value =
		serde_json::from_str(&JSON_First).expect("valid SurfaceTable.json");

	let Items = Value
		.get("surfaces")
		.and_then(|Each| Each.as_array())
		.expect("surfaces array");

	assert_eq!(Items.len(), Count);

	let Ids:Vec<&str> = Items
		.iter()
		.map(|Item| Item.get("id").and_then(|Each| Each.as_str()).unwrap())
		.collect();

	let mut Sorted = Ids.clone();

	Sorted.sort();

	assert_eq!(Ids, Sorted, "table rows must be sorted by id");

	assert!(Rs_First.contains("SURFACE_TABLE"));

	assert!(Rs_First.contains("pub struct Entry"));

	assert!(Ts_First.contains("SURFACE_TABLE"));

	assert!(!Ts_First.contains("__ROWS__"));

	let Loaded = Surface::Load::Fn(&Dir.path().join("SurfaceTable.json"))
		.expect("load table");

	assert_eq!(Loaded.len(), Count);

	assert_eq!(Loaded[0].Id, Ids[0]);

	assert_eq!(Loaded[0].Kind.As_Str(), Items[0]["kind"].as_str().unwrap());

	let Count_Again = Surface::Table::Fn(Dir.path()).expect("table again");

	assert_eq!(Count_Again, Count);

	assert_eq!(
		std::fs::read_to_string(Dir.path().join("SurfaceTable.json"))
			.expect("read json again"),

		JSON_First
	);

	assert_eq!(
		std::fs::read_to_string(Dir.path().join("SurfaceTable.rs"))
			.expect("read rs again"),

		Rs_First
	);

	assert_eq!(
		std::fs::read_to_string(Dir.path().join("SurfaceTable.ts"))
			.expect("read ts again"),

		Ts_First
	);

	let Missing = tempfile::tempdir().expect("empty dir");

	assert!(
		Surface::Table::Fn(Missing.path()).is_err(),

		"missing Schema.json must refuse"
	);
}

/// Checks `Load::Fn` accepts valid table JSON and refuses every malformed
/// shape with a path-naming error.
#[test]
fn Load_Validates_Table_JSON() {

	let Dir = tempfile::tempdir().expect("temp dir");

	let Valid = Dir.path().join("SurfaceTable.json");

	Hosted::JSON::Write(
		&Valid,

		&json!({
			"surfaces": [
				{
					"declared": true,
					"id": "window.showInformationMessage",
					"kind": "callable",
					"name": "showInformationMessage",
					"namespace": "window",
					"observed": false,
					"surface": "window.showInformationMessage"
				},
				{
					"declared": false,
					"id": "VSCodeAPI/tasks/fetchTasks",
					"kind": "callable",
					"name": "fetchTasks",
					"namespace": "VSCodeAPI/tasks",
					"observed": true,
					"surface": "VSCodeAPI/tasks/fetchTasks"
				}
			]
		}),
	)
	.expect("write valid table");

	let Rows = Surface::Load::Fn(&Valid).expect("load valid table");

	assert_eq!(Rows.len(), 2);

	assert_eq!(Rows[0].Id, "VSCodeAPI/tasks/fetchTasks");

	assert_eq!(Rows[1].Id, "window.showInformationMessage");

	assert_eq!(Rows[0].Kind, Kind::Callable);

	assert!(!Rows[0].Declared);

	assert!(Rows[0].Observed);

	let Missing = Dir.path().join("missing.json");

	let Error = Surface::Load::Fn(&Missing).expect_err("missing file");

	assert!(Error.contains("missing.json"), "{Error}");

	let Malformed = Dir.path().join("malformed.json");

	std::fs::write(&Malformed, "not json").expect("write malformed");

	assert!(Surface::Load::Fn(&Malformed).is_err());

	let No_Surfaces = Dir.path().join("no-surfaces.json");

	Hosted::JSON::Write(&No_Surfaces, &json!({})).expect("write no surfaces");

	let Error =
		Surface::Load::Fn(&No_Surfaces).expect_err("missing surfaces array");

	assert!(Error.contains("missing `surfaces` array"), "{Error}");

	let Cases = [
		("non-object", json!("bad")),

		(
			"missing-id",

			json!({
				"declared": true,
				"kind": "callable",
				"name": "x",
				"namespace": "n",
				"observed": true,
				"surface": "x"
			}),
		),

		(
			"empty-name",

			json!({
				"declared": true,
				"id": "x",
				"kind": "callable",
				"name": "",
				"namespace": "n",
				"observed": true,
				"surface": "x"
			}),
		),

		(
			"bad-kind",

			json!({
				"declared": true,
				"id": "x",
				"kind": "other",
				"name": "x",
				"namespace": "n",
				"observed": true,
				"surface": "x"
			}),
		),

		(
			"bad-declared",

			json!({
				"declared": "yes",
				"id": "x",
				"kind": "callable",
				"name": "x",
				"namespace": "n",
				"observed": true,
				"surface": "x"
			}),
		),
	];

	for (Name, Item) in Cases {
		let Path = Dir.path().join(format!("{Name}.json"));

		Hosted::JSON::Write(&Path, &json!({ "surfaces": [Item] }))
			.expect("write invalid table");

		let Error =
			Surface::Load::Fn(&Path).expect_err("malformed entry must refuse");

		assert!(Error.contains("surfaces[0]"), "{Name}: {Error}");
	}
}

/// Checks observed coverage surfaces augment `Dictionary.json` sorted, unique
/// and deterministically, while bare schema symbols are pruned and ignored.
#[test]
fn Dictionary_Augment_Adds_Observed_Surfaces_Deterministically() {

	let Dir = tempfile::tempdir().expect("temp dir");

	let Path = Dir.path().join("Dictionary.json");

	Hosted::JSON::Write(
		&Path,

		&json!({
			"surfaces": [
				"VSCodeAPI/tasks/fetchTasks",
				"VSCodeAPI/env/openExternal",
				"registerHoverProvider",
				"VSCodeAPI/tasks/fetchTasks"
			]
		}),
	)
	.expect("write Dictionary.json");

	Hosted::JSON::Write(
		&Dir.path().join("Coverage.json"),

		&json!({
			"observed": [
				"VSCodeAPI/comments/createCommentController",
				"ExtHostRPC/MainThreadChatAgentsShape2",
				"registerHoverProvider",
				"hoverProvider"
			]
		}),
	)
	.expect("write Coverage.json");

	let Count = Input::Dictionary::Augment(Dir.path()).expect("augment");

	assert_eq!(Count, 4);

	let First = std::fs::read(&Path).expect("read dictionary bytes");

	let Value = Hosted::JSON::Read(&Path).expect("read dictionary");

	let Surfaces:Vec<&str> = Value
		.get("surfaces")
		.and_then(|Item| Item.as_array())
		.expect("surfaces array")
		.iter()
		.map(|Item| Item.as_str().expect("string surface"))
		.collect();

	assert_eq!(
		Surfaces,

		vec![
			"ExtHostRPC/MainThreadChatAgentsShape2",

			"VSCodeAPI/comments/createCommentController",

			"VSCodeAPI/env/openExternal",

			"VSCodeAPI/tasks/fetchTasks"
		]
	);

	assert_eq!(
		Input::Dictionary::Augment(Dir.path()).expect("augment again"),

		4
	);

	assert_eq!(
		std::fs::read(&Path).expect("read dictionary bytes again"),

		First,

		"repeated dictionary augmentation must be byte-identical"
	);
}

/// Checks `Surface::Table` augments the candidate dictionary with observed
/// surfaces, drops bare names from the dictionary while keeping schema-declared
/// bare rows unobserved, and writes byte-identical JSON, Rust and TypeScript.
#[test]
fn Table_Augments_Candidates_With_Observed_Surfaces() {

	let Dictionary:BBTreeSet<String> = BBTreeSet::from([
		"VSCodeAPI/env/openExternal".to_string(),

		"registerHoverProvider".to_string(),
	]);

	let Dir = Table_Dir(&Dictionary);

	Hosted::JSON::Write(
		&Dir.path().join("Coverage.json"),

		&json!({
			"observed": [
				"VSCodeAPI/comments/createCommentController",
				"ExtHostRPC/MainThreadChatAgentsShape2",
				"registerHoverProvider"
			]
		}),
	)
	.expect("write Coverage.json");

	let Count = Surface::Table::Fn(Dir.path()).expect("table");

	let Mutated:BBTreeSet<String> = BBTreeSet::from([
		"VSCodeAPI/env/openExternal".to_string(),

		"VSCodeAPI/comments/createCommentController".to_string(),

		"ExtHostRPC/MainThreadChatAgentsShape2".to_string(),
	]);

	assert_eq!(Count, Surface::Rows::Fn(&Model(), &Mutated).len());

	let JSON_First =
		std::fs::read_to_string(Dir.path().join("SurfaceTable.json"))
			.expect("read SurfaceTable.json");

	let Rs_First = std::fs::read_to_string(Dir.path().join("SurfaceTable.rs"))
		.expect("read SurfaceTable.rs");

	let Ts_First = std::fs::read_to_string(Dir.path().join("SurfaceTable.ts"))
		.expect("read SurfaceTable.ts");

	let Value:serde_json::Value =
		serde_json::from_str(&JSON_First).expect("valid SurfaceTable.json");

	let Items = Value
		.get("surfaces")
		.and_then(|Each| Each.as_array())
		.expect("surfaces array");

	let Observed = Items
		.iter()
		.find(|Item| {
			Item.get("id").and_then(|Each| Each.as_str())

				== Some("ExtHostRPC/MainThreadChatAgentsShape2")
		})
		.expect("shape observed row");

	assert_eq!(
		Observed.get("observed").and_then(|Each| Each.as_bool()),

		Some(true)
	);

	assert_eq!(
		Observed.get("declared").and_then(|Each| Each.as_bool()),

		Some(false)
	);

	let Comment = Items
		.iter()
		.find(|Item| {
			Item.get("id").and_then(|Each| Each.as_str())

				== Some("VSCodeAPI/comments/createCommentController")
		})
		.expect("comment observed row");

	assert_eq!(
		Comment.get("observed").and_then(|Each| Each.as_bool()),

		Some(true)
	);

	assert_eq!(
		Comment.get("surface").and_then(|Each| Each.as_str()),

		Some("VSCodeAPI/comments/createCommentController")
	);

	let Bare = Items
		.iter()
		.find(|Item| {
			Item.get("id").and_then(|Each| Each.as_str())

				== Some("registerHoverProvider")
		})
		.expect("schema-declared bare row");

	assert_eq!(
		Bare.get("declared").and_then(|Each| Each.as_bool()),

		Some(true)
	);

	assert_eq!(
		Bare.get("observed").and_then(|Each| Each.as_bool()),

		Some(false)
	);

	assert!(
		!Items.iter().any(|Item| {
			let Id = Item.get("id").and_then(|Each| Each.as_str());

			let Observed = Item.get("observed").and_then(|Each| Each.as_bool());

			Id == Some("registerHoverProvider") && Observed == Some(true)
		}),

		"bare schema symbol must not be observed or dictionary-derived"
	);

	assert!(
		!Items.iter().any(|Item| {
			let Id = Item.get("id").and_then(|Each| Each.as_str());

			let Declared = Item.get("declared").and_then(|Each| Each.as_bool());

			Declared == Some(false) && !Id.unwrap_or("").contains('/')
		}),

		"no dictionary-derived bare row may reach the surface table"
	);

	assert_eq!(Surface::Table::Fn(Dir.path()).expect("table again"), Count);

	assert_eq!(
		std::fs::read_to_string(Dir.path().join("SurfaceTable.json"))
			.expect("read json again"),

		JSON_First
	);

	assert_eq!(
		std::fs::read_to_string(Dir.path().join("SurfaceTable.rs"))
			.expect("read rs again"),

		Rs_First
	);

	assert_eq!(
		std::fs::read_to_string(Dir.path().join("SurfaceTable.ts"))
			.expect("read ts again"),

		Ts_First
	);
}
