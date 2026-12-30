//! # LibraryExtension::Synthetic::Fn: write the synthetic extension package
//!
//! ## Contract
//!
//! - Leaf `Fn` of `LibraryExtension::Synthetic`; the parent router contract
//!   applies.

/// Writes the synthetic extension package into `Out`.
///
/// Writes `extension.js` (Rest-compiled base + schema-derived calls),
/// `package.json` (schema-derived contributes), `Dictionary.json`,
/// `UIScenarios.json` (from `WaterDir/UI.json` when present), `FuzzSkip.json`
/// and `API.json`. Returns the number of generated schema method call sites.
///
/// # Errors
///
/// Returns `Dictionary_Missing`, `Schema_Has_No_Languages_Methods`, an
/// incomplete schema parameter, `Policy_Missing`, `Policy_Invalid: <reason>`,
/// or a write error.
pub fn Fn(Model:&Model, Dictionary:&Path, Out:&Path) -> Result<usize, String> {

	let WaterDir = Dictionary.parent().unwrap_or(Path::new("."));

	super::With_Policy::Fn(Model, Dictionary, WaterDir, None, Out)
}

use std::path::Path;

use Schema::Schema::Shape::Model::Struct as Model;
