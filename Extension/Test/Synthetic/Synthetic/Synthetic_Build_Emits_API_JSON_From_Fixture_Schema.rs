//! # LibraryExtension::Test::Synthetic::Synthetic::Synthetic_Build_Emits_API_JSON_From_Fixture_Schema: Synthetic_Build_Emits_API_JSON_From_Fixture_Schema
//!
//! ## Contract
//!
//! - Leaf `Synthetic::Synthetic_Build_Emits_API_JSON_From_Fixture_Schema` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

#[test]
fn Fn() {

	let Model = crate::Support::Model::Fixture_Schema_Model::Fn();

	let Dir = tempfile::tempdir().expect("temp dir");

	let Dictionary = crate::Support::Fixture::Write_Dictionary::Fn(Dir.path());

	crate::Support::Fixture::Write_Policy::Fn(Dir.path());

	let Out = Dir.path().join("out");

	assert_eq!(
		Build::Synthetic::Fn::Fn(
			&crate::Support::Path::Fixture_Schema::Fn(),

			&Dictionary,

			&Out
		)
		.expect("synthetic build from fixture schema"),

		1
	);

	assert!(Out.join("API.json").is_file());

	assert!(Out.join("FuzzSkip.json").is_file());

	let API_Text =
		std::fs::read_to_string(Out.join("API.json")).expect("read API.json");

	let API:serde_json::Value =
		serde_json::from_str(&API_Text).expect("API.json is valid JSON");

	// The emitted map is exactly the schema's first-overload parameter map
	// derived from fixture facts (no hardcoded API list).
	let Expected =
		serde_json::to_value(Schema::Schema::Operation::API_Params::Fn(&Model))
			.expect("API_Params serializes");

	assert_eq!(API, Expected);

	let Show = API["window.showInformationMessage"]
		.as_array()
		.expect("showInformationMessage params");

	// First overload wins: message: string, items: any[] (optional).
	assert_eq!(Show.len(), 2);

	assert_eq!(Show[0]["name"], serde_json::json!("message"));

	assert_eq!(Show[0]["type"], serde_json::json!("string"));

	assert_eq!(Show[0]["optional"], serde_json::json!(false));

	assert_eq!(Show[1]["name"], serde_json::json!("items"));

	assert_eq!(Show[1]["type"], serde_json::json!("any[]"));

	assert_eq!(Show[1]["optional"], serde_json::json!(true));

	let Open = API["workspace.openTextDocument"]
		.as_array()
		.expect("openTextDocument params");

	assert_eq!(Open.len(), 2);

	assert_eq!(Open[0]["type"], serde_json::json!("Uri"));

	assert_eq!(Open[1]["optional"], serde_json::json!(true));

	let Register = API["languages.registerHoverProvider"]
		.as_array()
		.expect("registerHoverProvider params");

	assert_eq!(Register.len(), 2);

	assert_eq!(Register[0]["type"], serde_json::json!("DocumentSelector"));

	assert_eq!(Register[1]["type"], serde_json::json!("HoverProvider"));

	// The synthetic extension loads the generated map and synthesizes typed
	// arguments with a fuzzy fallback; no per-API method list is embedded.
	let Extension_Text = std::fs::read_to_string(Out.join("extension.js"))
		.expect("read extension.js");

	crate::Support::Assert::Assert_Js_Parses::Fn(&Extension_Text);

	for Needle in [
		"\"API.json\"",

		"function LoadAPIParams(",

		"function BuildTypedArgs(",

		"function TypedSample(",

		"function SurfaceMethodKey(",

		"VSCode.Uri.file(\"/tmp/water-probe\")",

		"new VSCode.Position(0, 0)",

		"new VSCode.Range(0, 0, 0, 0)",

		"CancellationTokenSource",

		"Typed !== null",

		"SampleFor(Member, Index)",
	] {
		assert!(
			Extension_Text.contains(Needle),

			"generated extension missing typed-args logic: {Needle}"
		);
	}

	assert!(
		!Extension_Text.contains("\"window.showInformationMessage\""),

		"API method list must not be hardcoded in extension.js"
	);

	// The fixture schema has no comments API entry: no comments call site or
	// surface is emitted and the extras map stays empty.
	assert!(
		!Extension_Text.contains("VSCode.comments.createCommentController")
	);

	assert!(
		!Extension_Text
			.contains("\"VSCodeAPI/comments/createCommentController\"")
	);

	assert!(Extension_Text.contains("const __WaterSyntheticExtras = {};"));
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use LibraryExtension::{Build, Extension as Compiled, Synthetic};

use Schema::Schema::Shape::Model::Struct as Model;
