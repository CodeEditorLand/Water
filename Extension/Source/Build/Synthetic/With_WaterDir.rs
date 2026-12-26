//! # LibraryExtension::Build::Synthetic::With_WaterDir: With Water Dir
//!
//! ## Contract
//!
//! - Leaf `With_WaterDir` of `LibraryExtension::Build::Synthetic`; the parent
//!   router contract applies.

/// Reads `Schema` (`Schema.json`) and writes the synthetic extension
/// package from `WaterDir` (`Dictionary.json` and `Policy.json`), or from
/// the explicit `Policy` path when given.
///
/// # Errors
///
/// Returns `Schema_Missing`, `Schema_Invalid: <reason>`,
/// `Dictionary_Missing`, `Policy_Missing`, `Policy_Invalid: <reason>`,
/// `Schema_Has_No_Languages_Methods`, an incomplete schema parameter, or a
/// write error.
pub fn Fn(
	Schema:&Path,

	WaterDir:&Path,

	Policy:Option<&Path>,

	Out:&Path,
) -> Result<usize, String> {

	let Dictionary = WaterDir.join("Dictionary.json");

	Build_From::Fn(Schema, &Dictionary, WaterDir, Policy, Out)
}

use std::path::Path;

use super::Build_From;
