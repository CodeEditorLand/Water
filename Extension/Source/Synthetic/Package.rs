//! # LibraryExtension::Synthetic::Package: schema-derived package.json
//!
//! ## Contract
//!
//! - `Languages_Methods` returns the exact `languages.register*Provider`
//!   methods in schema order.
//! - `Comment_Controller` returns the `comments.createCommentController` API
//!   entry when present.
//! - `Package_Of` builds the generated `package.json` value and refuses a
//!   schema with no language methods (`Schema_Has_No_Languages_Methods`).
//!
//! ## Limits
//!
//! - Reads the schema model only; it does not write the file.
//! - The generated `package.json` is a fixed shape; no extension metadata.

use Schema::Schema::{API, Method, Model};

/// Returns the exact `languages.register*Provider` methods from the schema, in
/// schema order.
pub fn Languages_Methods(Model:&Model) -> Vec<&Method> {

	Model
		.Methods
		.iter()
		.filter(|Method| {
			Method.Namespace == "languages"
				&& Method.Name.starts_with("register")

				&& Method.Name.ends_with("Provider")
		})
		.collect()
}

/// Returns the exact `comments.createCommentController` API entry from the
/// schema, when present.
pub fn Comment_Controller(Model:&Model) -> Option<&API::Struct> {

	Model.API.iter().find(|Entry| {
		Entry.Namespace == "comments" && Entry.Name == "createCommentController"
	})
}

/// Builds the generated `package.json` value from schema facts.
///
/// # Errors
///
/// Returns `Schema_Has_No_Languages_Methods` when the schema has no
/// `languages.register*Provider` method.
pub fn Package_Of(Model:&Model) -> Result<serde_json::Value, String> {

	let Methods = Languages_Methods(Model);

	if Methods.is_empty() {
		return Err("Schema_Has_No_Languages_Methods".to_string());
	}

	let mut Commands:Vec<serde_json::Value> = vec![
		serde_json::json!({
			"command": "waterProbe.fuzz",
			"title": "Water Probe: Fuzz surfaces"
		}),

		serde_json::json!({
			"command": "waterProbe.find",
			"title": "Water Probe: Fuzzy find surfaces"
		}),

		serde_json::json!({
			"command": "waterProbe.ui",
			"title": "Water Probe: Drive UI surfaces"
		}),
	];

	for Method in &Methods {
		Commands.push(serde_json::json!({
			"command": format!("waterProbe.call.{}", Method.Name),
			"title": format!("Water Probe: Call {}", Method.Name)
		}));
	}

	Ok(serde_json::json!({
		"activationEvents": ["*"],
		"contributes": {
			"commands": Commands,
			"languages": [
				{
					"aliases": ["Water Probe"],
					"extensions": [".waterprobe"],
					"id": "water-probe"
				}
			]
		},
		"description": "Procedural reverse probe: schema-derived synthetic VS Code surface calls",
		"displayName": "Water Probe",
		"engines": { "vscode": "^1.80.0" },
		"main": "./extension.js",
		"name": "water-probe",
		"publisher": "water",
		"version": "0.0.1"
	}))
}
