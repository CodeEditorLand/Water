//! # LibraryExtension::Build::Synthetic::Build_From: Build From
//!
//! ## Contract
//!
//! - Leaf `Build_From` of `LibraryExtension::Build::Synthetic`; the parent
//!   router contract applies.

/// Shared schema-read then synthetic-package writer.
pub(super) fn Fn(
	Schema:&Path,

	Dictionary:&Path,

	WaterDir:&Path,

	Policy:Option<&Path>,

	Out:&Path,
) -> Result<usize, String> {

	if !Schema.is_file() {
		return Err("Schema_Missing".to_string());
	}

	let Model:Model = serde_json::from_value(
		Hosted::JSON::Read::Fn(Schema)
			.map_err(|Error| format!("Schema_Invalid: {Error}"))?,
	)
	.map_err(|Error| format!("Schema_Invalid: {Error}"))?;

	crate::Synthetic::With_Policy::Fn(&Model, Dictionary, WaterDir, Policy, Out)
}

use std::path::Path;

use Schema::Schema::Shape::Model::Struct as Model;
