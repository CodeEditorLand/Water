//! # Core::Test::Surface::Artifact::Table_Augments_Candidates_With_Observed_Surfaces: Table_Augments_Candidates_With_Observed_Surfaces
//!
//! ## Contract
//!
//! - Leaf `Artifact::Table_Augments_Candidates_With_Observed_Surfaces` of
//!   `Core::Test::Surface`; the parent router contract applies.

/// Checks `Surface::Table` augments the candidate dictionary with observed
/// surfaces, drops bare names from the dictionary while keeping schema-declared
/// bare rows unobserved, and writes byte-identical JSON, Rust and TypeScript.
#[test]
fn Fn() {

	let Dictionary:BBTreeSet<String> = BBTreeSet::from([
		"VSCodeAPI/env/openExternal".to_string(),

		"registerHoverProvider".to_string(),
	]);

	let Dir = crate::Support::Table_Dir::Fn(&Dictionary);

	Hosted::JSON::Write::Fn(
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

	let Count = Surface::Artifact::Table::Fn(Dir.path()).expect("table");

	let Mutated:BBTreeSet<String> = BBTreeSet::from([
		"VSCodeAPI/env/openExternal".to_string(),

		"VSCodeAPI/comments/createCommentController".to_string(),

		"ExtHostRPC/MainThreadChatAgentsShape2".to_string(),
	]);

	assert_eq!(
		Count,

		Surface::Artifact::Rows::Fn(&crate::Support::Model::Fn(), &Mutated)
			.len()
	);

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
			let ID = Item.get("id").and_then(|Each| Each.as_str());

			let Observed = Item.get("observed").and_then(|Each| Each.as_bool());

			ID == Some("registerHoverProvider") && Observed == Some(true)
		}),

		"bare schema symbol must not be observed or dictionary-derived"
	);

	assert!(
		!Items.iter().any(|Item| {
			let ID = Item.get("id").and_then(|Each| Each.as_str());

			let Declared = Item.get("declared").and_then(|Each| Each.as_bool());

			Declared == Some(false) && !ID.unwrap_or("").contains('/')
		}),

		"no dictionary-derived bare row may reach the surface table"
	);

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
