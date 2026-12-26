//! # Core::Test::Surface::Schema::Aliases_Exclude_Callable_Paths_But_Not_Fields: Aliases_Exclude_Callable_Paths_But_Not_Fields
//!
//! ## Contract
//!
//! - Leaf `Schema::Aliases_Exclude_Callable_Paths_But_Not_Fields` of
//!   `Core::Test::Surface`; the parent router contract applies.

/// Checks that aliases exclude callable paths and keep fields, and that the
/// union variants differ on aliases.
#[test]
fn Fn() {

	let Model = crate::Support::Model::Fn();

	let Dictionary:BBTreeSet<String> = BBTreeSet::from([
		"VSCodeAPI/languages/registerHoverProvider".to_string(),

		"VSCodeAPI/languages/hoverProvider".to_string(),

		"VSCodeAPI/tasks/fetchTasks".to_string(),

		"registerHoverProvider".to_string(),
	]);

	assert_eq!(
		Surface::Dictionary::Aliases::Fn(&Model, &Dictionary)
			.iter()
			.cloned()
			.collect::<Vec<_>>(),

		vec!["VSCodeAPI/languages/registerHoverProvider"]
	);

	let Union = Surface::Union::Union_Declared::Fn(&Model, &Dictionary);

	assert!(!Union.contains("VSCodeAPI/languages/registerHoverProvider"));

	assert!(Union.contains("VSCodeAPI/languages/hoverProvider"));

	assert!(Union.contains("VSCodeAPI/tasks/fetchTasks"));

	assert_eq!(Union.len(), 6);

	let All = Surface::Union::Union_Declared_All::Fn(&Model, &Dictionary);

	assert!(All.contains("VSCodeAPI/languages/registerHoverProvider"));

	assert_eq!(All.len(), 7);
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
