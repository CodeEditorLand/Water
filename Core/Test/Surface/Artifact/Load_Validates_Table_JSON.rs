//! # Core::Test::Surface::Artifact::Load_Validates_Table_JSON: Load_Validates_Table_JSON
//!
//! ## Contract
//!
//! - Leaf `Artifact::Load_Validates_Table_JSON` of `Core::Test::Surface`; the
//!   parent router contract applies.

/// Checks `Load::Fn` accepts valid table JSON and refuses every malformed
/// shape with a path-naming error.
#[test]
fn Fn() {

	let Dir = tempfile::tempdir().expect("temp dir");

	let Valid = Dir.path().join("SurfaceTable.json");

	Hosted::JSON::Write::Fn(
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

	let Rows = Surface::Artifact::Load::Fn(&Valid).expect("load valid table");

	assert_eq!(Rows.len(), 2);

	assert_eq!(Rows[0].ID, "VSCodeAPI/tasks/fetchTasks");

	assert_eq!(Rows[1].ID, "window.showInformationMessage");

	assert_eq!(Rows[0].Kind, Kind::Enum::Callable);

	assert!(!Rows[0].Declared);

	assert!(Rows[0].Observed);

	let Missing = Dir.path().join("missing.json");

	let Error =
		Surface::Artifact::Load::Fn(&Missing).expect_err("missing file");

	assert!(Error.contains("missing.json"), "{Error}");

	let Malformed = Dir.path().join("malformed.json");

	std::fs::write(&Malformed, "not json").expect("write malformed");

	assert!(Surface::Artifact::Load::Fn(&Malformed).is_err());

	let No_Surfaces = Dir.path().join("no-surfaces.json");

	Hosted::JSON::Write::Fn(&No_Surfaces, &json!({}))
		.expect("write no surfaces");

	let Error = Surface::Artifact::Load::Fn(&No_Surfaces)
		.expect_err("missing surfaces array");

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

		Hosted::JSON::Write::Fn(&Path, &json!({ "surfaces": [Item] }))
			.expect("write invalid table");

		let Error = Surface::Artifact::Load::Fn(&Path)
			.expect_err("malformed entry must refuse");

		assert!(Error.contains("surfaces[0]"), "{Name}: {Error}");
	}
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
