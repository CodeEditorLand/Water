//! # Harness::Harness::Stage::Activate::Data::Extension_Description: Extension Description
//!
//! ## Contract
//!
//! - Leaf `Extension_Description` of `Harness::Harness::Stage::Activate::Data`;
//!   the parent router contract applies.

/// Builds the `ExtensionDescription` for the synthetic extension from its
/// `package.json`.
///
/// # Errors
///
/// Returns `Synthetic_Manifest_Missing` when `package.json` cannot be read and
/// `Synthetic_Manifest_Invalid` when it is not a JSON object with string
/// `publisher` and `name` fields.
pub fn Fn(Path:&Path) -> Result<Value, String> {

	let ManifestPath = Path.join("package.json");

	let Text = std::fs::read_to_string(&ManifestPath)
		.map_err(|_| "Synthetic_Manifest_Missing".to_string())?;

	let Manifest = serde_json::from_str::<Value>(&Text)
		.map_err(|_| "Synthetic_Manifest_Invalid".to_string())?;

	let Some(Object) = Manifest.as_object() else {
		return Err("Synthetic_Manifest_Invalid".into());
	};

	let ID = format!(
		"{}.{}",

		Object
			.get("publisher")
			.and_then(Value::as_str)
			.ok_or_else(|| "Synthetic_Manifest_Invalid".to_string())?,

		Object
			.get("name")
			.and_then(Value::as_str)
			.ok_or_else(|| "Synthetic_Manifest_Invalid".to_string())?
	);

	let mut Description = Object.clone();

	Description.insert("id".to_string(), json!(ID));

	Description.insert(
		"identifier".to_string(),

		json!({ "_lower": ID.to_lowercase(), "value": ID }),
	);

	Description.insert("isBuiltin".to_string(), json!(false));

	Description.insert("isUserBuiltin".to_string(), json!(false));

	Description.insert("isUnderDevelopment".to_string(), json!(false));

	Description.insert("extensionLocation".to_string(), File_URI::Fn(Path));

	Description.insert("preRelease".to_string(), json!(false));

	Ok(Value::Object(Description))
}

use std::path::Path;

use serde_json::{Value, json};

use super::File_URI;
