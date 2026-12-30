//! # LibraryExtension::Build::API::Write_API_Data: Write API Data
//!
//! ## Contract
//!
//! - Leaf `Write_API_Data` of `LibraryExtension::Build::API`; the parent router
//!   contract applies.

/// Writes the generated `API.json` beside `extension.js` so the fuzzer can
/// synthesize typed arguments for `VSCodeAPI/<ns>/<method>` surfaces.
///
/// # Errors
///
/// Returns the write error of `Hosted::JSON::Write`.
pub fn Fn(
	Out:&Path,

	Model:&Schema::Schema::Shape::Model::Struct,
) -> Result<(), String> {

	Hosted::JSON::Write::Fn(&Out.join("API.json"), &API_Value::Fn(Model))
}

use std::path::{Path, PathBuf};

use super::API_Value;
