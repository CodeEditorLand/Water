//! # LibraryExtension::Build::Synthetic::Fn: Fn
//!
//! ## Contract
//!
//! - Leaf `Fn` of `LibraryExtension::Build::Synthetic`; the parent router contract applies.

use std::path::Path;

use super::Build_From;

/// Reads `Schema` (`Schema.json`), then writes the synthetic extension
/// package into `Out` using `Dictionary` for the fuzzer surface list. The
/// policy is read from `Dictionary`'s parent directory
/// (`<WaterDir>/Policy.json`).
///
/// # Errors
///
/// Returns `Schema_Missing`, `Schema_Invalid: <reason>`,
/// `Dictionary_Missing`, `Policy_Missing`, `Policy_Invalid: <reason>`,
/// `Schema_Has_No_Languages_Methods`, an incomplete schema parameter, or a
/// write error.
pub fn Fn(
	Schema:&Path,

	Dictionary:&Path,

	Out:&Path,
) -> Result<usize, String> {
	let WaterDir = Dictionary.parent().unwrap_or(Path::new("."));

	Build_From::Fn(Schema, Dictionary, WaterDir, None, Out)
}
