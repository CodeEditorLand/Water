//! # Core::Test::Surface::Artifact::Rows_Are_Deterministic_And_Resolve_Aliases: Rows_Are_Deterministic_And_Resolve_Aliases
//!
//! ## Contract
//!
//! - Leaf `Artifact::Rows_Are_Deterministic_And_Resolve_Aliases` of
//!   `Core::Test::Surface`; the parent router contract applies.

/// Checks deterministic sorted rows, declared/observed flags and dictionary
/// alias resolution for callables and fields.
#[test]
fn Fn() {

	let Model = crate::Support::Model::Fn();

	let Dictionary:BBTreeSet<String> = BBTreeSet::from([
		"VSCodeAPI/languages/registerHoverProvider".to_string(),

		"VSCodeAPI/languages/hoverProvider".to_string(),

		"VSCodeAPI/tasks/fetchTasks".to_string(),
	]);

	let Rows = Surface::Artifact::Rows::Fn(&Model, &Dictionary);

	assert_eq!(Rows, Surface::Artifact::Rows::Fn(&Model, &Dictionary));

	let IDs:Vec<&str> = Rows.iter().map(|Row| Row.ID.as_str()).collect();

	let mut Sorted = IDs.clone();

	Sorted.sort();

	assert_eq!(IDs, Sorted, "rows must be sorted by Id");

	assert_eq!(
		IDs.len(),

		IDs.iter().collect::<BBTreeSet<_>>().len(),

		"each exact Id must appear once"
	);

	let Alias = Rows
		.iter()
		.find(|Row| Row.ID == "VSCodeAPI/languages/registerHoverProvider")
		.expect("alias row");

	assert_eq!(Alias.Surface, "registerHoverProvider");

	assert_eq!(Alias.Kind, Kind::Enum::Callable);

	assert_eq!(Alias.Namespace, "VSCodeAPI/languages");

	assert_eq!(Alias.Name, "registerHoverProvider");

	assert!(!Alias.Declared);

	assert!(Alias.Observed);

	let Field = Rows
		.iter()
		.find(|Row| Row.ID == "VSCodeAPI/languages/hoverProvider")
		.expect("field path row");

	assert_eq!(Field.Surface, "VSCodeAPI/languages/hoverProvider");

	assert_eq!(Field.Kind, Kind::Enum::Field);

	assert_eq!(Field.Name, "hoverProvider");

	assert!(!Field.Declared);

	assert!(Field.Observed);

	let Unknown = Rows
		.iter()
		.find(|Row| Row.ID == "VSCodeAPI/tasks/fetchTasks")
		.expect("unknown path row");

	assert_eq!(Unknown.Surface, "VSCodeAPI/tasks/fetchTasks");

	assert_eq!(Unknown.Kind, Kind::Enum::Callable);

	assert_eq!(Unknown.Namespace, "VSCodeAPI/tasks");

	assert_eq!(Unknown.Name, "fetchTasks");

	let Callable = Rows
		.iter()
		.find(|Row| Row.ID == "registerHoverProvider")
		.expect("declared callable row");

	assert_eq!(Callable.Surface, "registerHoverProvider");

	assert!(Callable.Declared);

	assert!(!Callable.Observed);

	let API = Rows
		.iter()
		.find(|Row| Row.ID == "window.showInformationMessage")
		.expect("API row");

	assert_eq!(API.Kind, Kind::Enum::Callable);

	assert_eq!(API.Namespace, "window");

	assert!(API.Declared);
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
