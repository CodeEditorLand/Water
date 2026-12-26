//! # Core::Test::Surface::Schema::Gate_Accepts_Known_Identifiers_And_Refuses_Invalid_Ones: Gate_Accepts_Known_Identifiers_And_Refuses_Invalid_Ones
//!
//! ## Contract
//!
//! - Leaf `Schema::Gate_Accepts_Known_Identifiers_And_Refuses_Invalid_Ones` of
//!   `Core::Test::Surface`; the parent router contract applies.

/// Checks `Gate`/`Gate_All` acceptance and refusal messages.
#[test]
fn Fn() {

	let Model = crate::Support::Model::Fn();

	let Dictionary:BBTreeSet<String> = BBTreeSet::from([
		"fetchTasks".to_string(),

		"VSCodeAPI/tasks/fetchTasks".to_string(),
	]);

	Surface::Name::Gate::Fn("registerHoverProvider", &Model, &Dictionary)
		.expect("schema identifier passes");

	Surface::Name::Gate::Fn("fetchTasks", &Model, &Dictionary)
		.expect("dictionary identifier passes");

	let Unknown = Surface::Name::Gate::Fn("notInSchema", &Model, &Dictionary)
		.expect_err("unknown identifier must refuse");

	assert!(Unknown.contains("not a declared surface"), "{Unknown}");

	let Invalid = Surface::Name::Gate::Fn(
		"VSCodeAPI/tasks/fetchTasks",

		&Model,

		&Dictionary,
	)
	.expect_err("path is not a Rust identifier");

	assert!(Invalid.contains("not a valid Rust identifier"), "{Invalid}");

	let Set:BBTreeSet<String> = BBTreeSet::from([
		"registerHoverProvider".to_string(),

		"notInSchema".to_string(),

		"hover-provider".to_string(),
	]);

	let Error = Surface::Name::Gate_All::Fn(&Set, &Model, &Dictionary)
		.expect_err("gate must collect every violation");

	assert!(Error.contains("Naming gate refused"), "{Error}");

	assert!(Error.contains("notInSchema"), "{Error}");

	assert!(Error.contains("hover-provider"), "{Error}");
}

use bbtree::unsync::BBTreeSet;

use serde_json::json;

use Core::{
	Input,
	Join,
	Surface::{self, Identity::Kind},
};

use Schema::Schema::{
	API,
	Shape::{
		Field::Struct as Field,
		Interface::Struct as Interface,
		Method::Struct as Method,
		Model::Struct as Model,
	},
};
