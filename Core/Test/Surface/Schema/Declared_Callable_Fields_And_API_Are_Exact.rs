//! # Core::Test::Surface::Schema::Declared_Callable_Fields_And_API_Are_Exact: Declared_Callable_Fields_And_API_Are_Exact
//!
//! ## Contract
//!
//! - Leaf `Schema::Declared_Callable_Fields_And_API_Are_Exact` of
//!   `Core::Test::Surface`; the parent router contract applies.

/// Checks the exact declared, callable, field, API and symbol sets.
#[test]
fn Fn() {

	let Model = crate::Support::Model::Fn();

	assert_eq!(
		Surface::Schema::Declared::Fn(&Model)
			.iter()
			.cloned()
			.collect::<Vec<_>>(),

		vec![
			"completionProvider",

			"hoverProvider",

			"registerHoverProvider",

			"setNotebookTypeResolver"
		]
	);

	assert_eq!(
		Surface::Schema::Callable::Fn(&Model)
			.iter()
			.cloned()
			.collect::<Vec<_>>(),

		vec!["registerHoverProvider", "setNotebookTypeResolver"]
	);

	assert_eq!(
		Surface::Schema::Fields::Fn(&Model).iter().cloned().collect::<Vec<_>>(),

		vec!["completionProvider", "hoverProvider"]
	);

	assert_eq!(
		Surface::Schema::API::Fn(&Model).iter().cloned().collect::<Vec<_>>(),

		vec!["window.showInformationMessage"]
	);

	assert!(
		Surface::Schema::Declared_All::Fn(&Model)
			.contains("window.showInformationMessage")
	);

	assert!(
		Surface::Schema::Symbols::Fn(&Model)
			.contains("ILanguageFeaturesService"),

		"symbols include interface names"
	);

	assert!(
		Surface::Schema::Symbols::Fn(&Model).contains("registerHoverProvider"),

		"symbols include method targets"
	);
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
