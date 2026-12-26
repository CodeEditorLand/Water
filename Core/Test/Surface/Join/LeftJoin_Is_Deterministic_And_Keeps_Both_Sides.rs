//! # Core::Test::Surface::Join::LeftJoin_Is_Deterministic_And_Keeps_Both_Sides: LeftJoin_Is_Deterministic_And_Keeps_Both_Sides
//!
//! ## Contract
//!
//! - Leaf `Join::LeftJoin_Is_Deterministic_And_Keeps_Both_Sides` of
//!   `Core::Test::Surface`; the parent router contract applies.

/// Checks deterministic sorted left-join rows and metadata kind mapping.
#[test]
fn Fn() {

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

	let Model = crate::Support::Model::Fn();

	let Of = Join::Model::Fn(&Model, &Declared, &Observed);

	let Hover = Of
		.iter()
		.find(|Row| Row.Surface == "hoverProvider")
		.expect("hover row");

	assert_eq!(Hover.Kind, Kind::Enum::Field);

	assert_eq!(Hover.Namespace, "ILanguageFeaturesService");

	assert_eq!(Hover.Name, "hoverProvider");

	let Register = Of
		.iter()
		.find(|Row| Row.Surface == "registerHoverProvider")
		.expect("register row");

	assert_eq!(Register.Kind, Kind::Enum::Callable);

	assert_eq!(Register.Namespace, "languages");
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
