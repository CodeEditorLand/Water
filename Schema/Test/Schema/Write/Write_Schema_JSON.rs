//! # Schema::Test::Schema::Write::Write_Schema_JSON: Write_Schema_JSON
//!
//! ## Contract
//!
//! - Leaf `Write::Write_Schema_JSON` of `Schema::Test::Schema`; the parent
//!   router contract applies.

/// Asserts `Schema.json` carries the expected interfaces, methods and API
/// entries.
#[test]
fn Fn() {

	let Dir = tempfile::tempdir().expect("temp dir");

	assert_eq!(
		Schema::Operation::Fn::Fn(
			&crate::Support::Real_Features::Fn(),

			&crate::Support::Real_ExtHost::Fn(),

			Dir.path()
		)
		.expect("Schema.json written"),

		32 + 1 + 35
	);

	let Written = Dir.path().join("Schema.json");

	assert!(Written.is_file());

	let Value =
		Hosted::JSON::Read::Fn(&Written).expect("Schema.json is valid JSON");

	let Interfaces = Value
		.get("interfaces")
		.and_then(|Each| Each.as_array())
		.expect("interfaces array");

	assert_eq!(Interfaces.len(), 1);

	assert_eq!(Interfaces[0]["name"], "ILanguageFeaturesService");

	let Fields = Interfaces[0]
		.get("fields")
		.and_then(|Each| Each.as_array())
		.expect("fields array");

	assert_eq!(Fields.len(), 32);

	assert_eq!(Fields[0]["name"], "referenceProvider");

	assert_eq!(Fields[0]["type"], "LanguageFeatureRegistry<ReferenceProvider>");

	assert_eq!(Fields[0]["readonly"], true);

	let Methods = Value
		.get("methods")
		.and_then(|Each| Each.as_array())
		.expect("methods array");

	assert_eq!(Methods.len(), 35);

	assert_eq!(Methods[0]["name"], "registerCodeActionsProvider");

	assert_eq!(Methods[0]["namespace"], "languages");

	assert_eq!(Methods[0]["targets"][0], "registerCodeActionProvider");

	let InterfaceMethods = Interfaces[0]
		.get("methods")
		.and_then(|Each| Each.as_array())
		.expect("interface methods array");

	assert_eq!(InterfaceMethods.len(), 1);

	assert_eq!(InterfaceMethods[0]["name"], "setNotebookTypeResolver");

	let API =
		Value.get("api").and_then(|Each| Each.as_array()).expect("api array");

	assert_eq!(API.len(), 156);

	for Entry in API {
		assert!(
			Entry.get("namespace").and_then(|Each| Each.as_str()).is_some()
		);

		assert!(Entry.get("name").and_then(|Each| Each.as_str()).is_some());

		assert!(Entry.get("params").and_then(|Each| Each.as_array()).is_some());

		assert!(Entry.get("returns").and_then(|Each| Each.as_str()).is_some());
	}

	let Execute = API
		.iter()
		.find(|Each| {
			Each["namespace"] == "commands" && Each["name"] == "executeCommand"
		})
		.expect("commands.executeCommand api entry");

	assert_eq!(Execute["returns"], "Thenable<T>");

	assert_eq!(Execute["params"][0]["name"], "command");

	assert_eq!(Execute["params"][0]["type"], "string");

	assert_eq!(Execute["params"][0]["optional"], false);

	assert_eq!(Execute["params"][1]["name"], "rest");

	assert_eq!(Execute["params"][1]["type"], "any[]");

	assert_eq!(Execute["params"][1]["optional"], true);

	let Types = Value
		.get("types")
		.and_then(|Each| Each.as_object())
		.expect("types object");

	assert_eq!(
		Types
			.get("interfaces")
			.and_then(|Each| Each.as_array())
			.expect("types interfaces")
			.len(),

		306
	);

	assert_eq!(
		Types
			.get("classes")
			.and_then(|Each| Each.as_array())
			.expect("types classes")
			.len(),

		123
	);

	assert_eq!(
		Types
			.get("enums")
			.and_then(|Each| Each.as_array())
			.expect("types enums")
			.len(),

		65
	);

	assert_eq!(
		Types
			.get("aliases")
			.and_then(|Each| Each.as_array())
			.expect("types aliases")
			.len(),

		20
	);

	assert_eq!(
		Types
			.get("events")
			.and_then(|Each| Each.as_array())
			.expect("types events")
			.len(),

		55
	);

	assert_eq!(
		Types
			.get("namespaces")
			.and_then(|Each| Each.as_array())
			.expect("types namespaces")
			.len(),

		15
	);

	assert_eq!(
		Types
			.get("variables")
			.and_then(|Each| Each.as_array())
			.expect("types variables")
			.len(),

		93
	);

	assert_eq!(
		Types
			.get("functions")
			.and_then(|Each| Each.as_array())
			.expect("types functions")
			.len(),

		156
	);
}

use std::path::{Path, PathBuf};

use Schema::Schema;
