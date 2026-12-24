//! # LibraryExtension::Build::Synthetic::From_Model: From Model
//!
//! ## Contract
//!
//! - Leaf `From_Model` of `LibraryExtension::Build::Synthetic`; the parent router contract applies.

/// Writes the synthetic extension package directly from a parsed model.
///
/// # Errors
///
/// Returns `Dictionary_Missing`, `Policy_Missing`,
/// `Policy_Invalid: <reason>`, `Schema_Has_No_Languages_Methods`, a
/// incomplete schema parameter, or a write error.
pub fn Fn(
	Model:&Model,

	Dictionary:&Path,

	Out:&Path,
) -> Result<usize, String> {
	let WaterDir = Dictionary.parent().unwrap_or(Path::new("."));

	crate::Synthetic::With_Policy::Fn(Model, Dictionary, WaterDir, None, Out)
}

use std::path::Path;

use Schema::Schema::Shape::Model::Struct as Model;
