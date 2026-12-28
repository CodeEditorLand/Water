//! # Core::Test::Surface::Artifact::Table_Writes_Deterministic_JSON_Rust_And_TypeScript: Table_Writes_Deterministic_JSON_Rust_And_TypeScript
//!
//! ## Contract
//!
//! - Leaf `Artifact::Table_Writes_Deterministic_JSON_Rust_And_TypeScript` of
//!   `Core::Test::Surface`; the parent router contract applies.

/// Checks that the shared table writes byte-identical JSON, Rust and
/// TypeScript artifacts across repeated runs and that JSON rows round-trip
/// through `Load::Fn`.
#[test]
fn Fn() {

	let Dictionary:BBTreeSet<String> = BBTreeSet::from([
		"VSCodeAPI/languages/registerHoverProvider".to_string(),

		"VSCodeAPI/tasks/fetchTasks".to_string(),
	]);

	let Dir = crate::Support::Table_Dir::Fn(&Dictionary);

	let Count = Surface::Artifact::Table::Fn(Dir.path()).expect("table");

	let JSON_First =
		std::fs::read_to_string(Dir.path().join("SurfaceTable.json"))
			.expect("read SurfaceTable.json");

	let Rs_First = std::fs::read_to_string(Dir.path().join("SurfaceTable.rs"))
		.expect("read SurfaceTable.rs");

	let Ts_First = std::fs::read_to_string(Dir.path().join("SurfaceTable.ts"))
		.expect("read SurfaceTable.ts");

	assert_eq!(
		Count,

		Surface::Artifact::Rows::Fn(&crate::Support::Model::Fn(), &Dictionary)
			.len()
	);

	let Value:serde_json::Value =
		serde_json::from_str(&JSON_First).expect("valid SurfaceTable.json");

	let Items = Value
		.get("surfaces")
		.and_then(|Each| Each.as_array())
		.expect("surfaces array");

	assert_eq!(Items.len(), Count);

	let IDs:Vec<&str> = Items
		.iter()
		.map(|Item| Item.get("id").and_then(|Each| Each.as_str()).unwrap())
		.collect();

	let mut Sorted = IDs.clone();

	Sorted.sort();

	assert_eq!(IDs, Sorted, "table rows must be sorted by id");

	assert!(Rs_First.contains("SURFACE_TABLE"));

	assert!(Rs_First.contains("pub struct Entry"));

	assert!(Ts_First.contains("SURFACE_TABLE"));

	assert!(!Ts_First.contains("__ROWS__"));

	let Loaded =
		Surface::Artifact::Load::Fn(&Dir.path().join("SurfaceTable.json"))
			.expect("load table");

	assert_eq!(Loaded.len(), Count);

	assert_eq!(Loaded[0].ID, IDs[0]);

	assert_eq!(Loaded[0].Kind.As_Str(), Items[0]["kind"].as_str().unwrap());

	assert_eq!(
		Surface::Artifact::Table::Fn(Dir.path()).expect("table again"),

		Count
	);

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

	assert!(
		Surface::Artifact::Table::Fn(
			tempfile::tempdir().expect("empty dir").path()
		)
		.is_err(),

		"missing Schema.json must refuse"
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
