//! # Core::Test::Surface::Artifact::Dictionary_Augment_Adds_Observed_Surfaces_Deterministically: Dictionary_Augment_Adds_Observed_Surfaces_Deterministically
//!
//! ## Contract
//!
//! - Leaf `Artifact::Dictionary_Augment_Adds_Observed_Surfaces_Deterministically` of `Core::Test::Surface`; the parent router contract applies.

/// Checks observed coverage surfaces augment `Dictionary.json` sorted, unique
/// and deterministically, while bare schema symbols are pruned and ignored.
#[test]
fn Fn() {

	let Dir = tempfile::tempdir().expect("temp dir");

	let Path = Dir.path().join("Dictionary.json");

	Hosted::JSON::Write::Fn(
		&Path,

		&json!({
			"surfaces": [
				"VSCodeAPI/tasks/fetchTasks",
				"VSCodeAPI/env/openExternal",
				"registerHoverProvider",
				"VSCodeAPI/tasks/fetchTasks"
			]
		}),
	)
	.expect("write Dictionary.json");

	Hosted::JSON::Write::Fn(
		&Dir.path().join("Coverage.json"),

		&json!({
			"observed": [
				"VSCodeAPI/comments/createCommentController",
				"ExtHostRPC/MainThreadChatAgentsShape2",
				"registerHoverProvider",
				"hoverProvider"
			]
		}),
	)
	.expect("write Coverage.json");

	assert_eq!(Input::Dictionary::Augment::Fn(Dir.path()).expect("augment"), 4);

	let First = std::fs::read(&Path).expect("read dictionary bytes");

	let Value = Hosted::JSON::Read::Fn(&Path).expect("read dictionary");

	let Surfaces:Vec<&str> = Value
		.get("surfaces")
		.and_then(|Item| Item.as_array())
		.expect("surfaces array")
		.iter()
		.map(|Item| Item.as_str().expect("string surface"))
		.collect();

	assert_eq!(
		Surfaces,

		vec![
			"ExtHostRPC/MainThreadChatAgentsShape2",

			"VSCodeAPI/comments/createCommentController",

			"VSCodeAPI/env/openExternal",

			"VSCodeAPI/tasks/fetchTasks"
		]
	);

	assert_eq!(
		Input::Dictionary::Augment::Fn(Dir.path()).expect("augment again"),

		4
	);

	assert_eq!(
		std::fs::read(&Path).expect("read dictionary bytes again"),

		First,

		"repeated dictionary augmentation must be byte-identical"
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
