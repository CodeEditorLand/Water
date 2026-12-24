//! # Reverse::Test::Reverse::Gate::Naming_Gate_Refuses_Unknown_Identifier: Naming_Gate_Refuses_Unknown_Identifier
//!
//! ## Contract
//!
//! - Leaf `Gate::Naming_Gate_Refuses_Unknown_Identifier` of `Reverse::Test::Reverse`; the parent router contract applies.

/// Asserts gate acceptance and refusal messages and exact normalization
/// without case folding or token overlap.
#[test]
fn Fn() {
	let Model = crate::Support::Fixture::Model::Fn();

	let Symbols = Symbols::Fn(&Model);

	let Dictionary:BBTreeSet<String> = BBTreeSet::from([
		"VSCodeAPI/tasks/fetchTasks".to_string(),
		"fetchTasks".to_string(),
	]);

	let mut Surfaces:BBTreeSet<String> = BBTreeSet::new();

	Surfaces.insert("hoverProvider".into());

	Surfaces.insert("registerHoverProvider".into());

	Gate::Fn(&Surfaces, &Model, &Dictionary)
		.expect("schema identifiers pass the gate");

	// The naming gate accepts dictionary surfaces as known names too.
	let Mut_Dictionary:BBTreeSet<String> =
		BBTreeSet::from(["fetchTasks".to_string()]);

	Gate::Fn(&Mut_Dictionary, &Model, &Dictionary)
		.expect("dictionary identifiers pass the gate");

	// A dictionary path is known but not a valid Rust identifier.
	let Path_Surface:BBTreeSet<String> =
		BBTreeSet::from(["VSCodeAPI/tasks/fetchTasks".to_string()]);

	let Error = Gate::Fn(&Path_Surface, &Model, &Dictionary)
		.expect_err("path is not a Rust identifier");

	assert!(
		Error.contains("not a valid Rust identifier"),
		"unexpected error: {Error}"
	);

	assert!(
		!Error.contains("not a declared surface"),
		"unexpected error: {Error}"
	);

	// Normalization is exact: no case folding, no token overlap.
	assert_eq!(
		Normalize::Fn("VSCodeAPI/languages/registerHoverProvider", &Symbols),
		Some("registerHoverProvider".to_string())
	);

	let Union = Union::Fn(&Model, &Dictionary);

	assert_eq!(
		Normalize::Fn("VSCodeAPI/tasks/fetchTasks", &Union),
		Some("VSCodeAPI/tasks/fetchTasks".to_string())
	);

	assert_eq!(
		Normalize::Fn("VSCodeAPI/languages/registerHoverProvider", &Union),
		Some("registerHoverProvider".to_string())
	);

	assert_eq!(
		Normalize::Fn("hoverProvider", &Symbols),
		Some("hoverProvider".into())
	);

	assert_eq!(
		Normalize::Fn(
			"VSCodeAPI/languages/registerHoverProviderExtra",
			&Symbols
		),
		None
	);

	assert_eq!(
		Normalize::Fn("VSCodeAPI/languages/registerhoverprovider", &Symbols),
		None
	);

	assert_eq!(
		Normalize::Fn("VSCodeAPI/window/registerHoverProvider", &Symbols),
		Some("registerHoverProvider".to_string())
	);

	Surfaces.insert("notInSchema".into());

	let Error =
		Gate::Fn(&Surfaces, &Model, &Dictionary).expect_err("gate must refuse");

	assert!(Error.contains("Naming gate refused"), "unexpected error: {Error}");

	assert!(Error.contains("notInSchema"), "unexpected error: {Error}");

	// An unknown identifier that is not a valid Rust identifier is refused too.
	let mut Invalid:BBTreeSet<String> = BBTreeSet::new();

	Invalid.insert("hover-provider".into());

	let Error = Gate::Fn(&Invalid, &Model, &Dictionary)
		.expect_err("invalid ident refused");

	assert!(Error.contains("Naming gate refused"), "unexpected error: {Error}");
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::{Code, JSON};

use ::Reverse::{
	Identity::{
		Aliases,
		Callable,
		Declared,
		Gate,
		Normalize,
		Preferred,
		Status,
		Symbols,
		Union,
	},
	Reverse,
};

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;
