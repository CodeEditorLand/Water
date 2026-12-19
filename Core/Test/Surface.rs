//! # WaterCore::Test::Surface: surface identity owner contract
//!
//! ## What this is
//!
//! Tests the single surface identity owner: declared/callable/field/API sets,
//! dictionary extraction and validation, aliases, exact schema-first
//! normalization, naming gate refusals, deterministic declared-left-join rows
//! (declared rows kept, observed unmatched kept) and metadata kind mapping.
//!
//! ## What it refuses
//!
//! - Any non-deterministic ordering, dropped declared row, dropped observed
//!   unmatched row, or wrong alias/gate classification: the test fails.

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

use std::collections::BTreeSet;

use serde_json::json;
use WaterCore::Surface::{self, Kind};
use WaterCore::{LeftJoin, LeftJoin_Of};
use WaterSchema::Schema::{API, Field, Interface, Method, Model};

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

				Targets:Vec::new(),
			}],
		}],

		Methods:vec![Method {
			Name:"registerHoverProvider".into(),

			Namespace:"languages".into(),

			Signature:"registerHoverProvider(selector: DocumentSelector, \
			           provider: HoverProvider): Disposable"
				.into(),

			Targets:vec!["registerHoverProvider".into()],
		}],

		API:vec![API {
			Namespace:"window".into(),

			Name:"showInformationMessage".into(),

			Params:Vec::new(),

			Returns:"Thenable<string | undefined>".into(),
		}],
	}
}

#[test]
fn Declared_Callable_Fields_And_Api_Are_Exact() {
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
		Surface::Declared_All(&Model)
			.contains("window.showInformationMessage")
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

	let Non_String =
		Surface::Dictionary_Checked(&json!({ "surfaces": [1] }))
			.expect_err("non-string entry must refuse");

	assert!(Non_String.contains("not a string"), "{Non_String}");
}

#[test]
fn Aliases_Exclude_Callable_Paths_But_Not_Fields() {
	let Model = Model();

	let Dictionary:BTreeSet<String> = BTreeSet::from([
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

#[test]
fn Normalize_Is_Exact_And_Schema_First() {
	let Schema:BTreeSet<String> =
		BTreeSet::from(["registerHoverProvider".to_string()]);

	let Dictionary:BTreeSet<String> = BTreeSet::from([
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
		Surface::Normalize("VSCodeAPI/languages/registerhoverprovider", &Schema),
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

#[test]
fn Gate_Accepts_Known_Identifiers_And_Refuses_Invalid_Ones() {
	let Model = Model();

	let Dictionary:BTreeSet<String> = BTreeSet::from([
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

	let Invalid = Surface::Gate(
		"VSCodeAPI/tasks/fetchTasks",
		&Model,
		&Dictionary,
	)
	.expect_err("path is not a Rust identifier");

	assert!(Invalid.contains("not a valid Rust identifier"), "{Invalid}");

	let Set:BTreeSet<String> = BTreeSet::from([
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

#[test]
fn LeftJoin_Is_Deterministic_And_Keeps_Both_Sides() {
	let Declared:BTreeSet<String> = BTreeSet::from([
		"hoverProvider".to_string(),
		"registerHoverProvider".to_string(),
	]);

	let Observed:BTreeSet<String> = BTreeSet::from([
		"registerHoverProvider".to_string(),
		"VSCodeAPI/tasks/fetchTasks".to_string(),
	]);

	let Rows = LeftJoin::Fn(&Declared, &Observed);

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
		LeftJoin::Fn(&Declared, &Observed),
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

	let Of = LeftJoin_Of::Fn(&Model, &Declared, &Observed);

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
