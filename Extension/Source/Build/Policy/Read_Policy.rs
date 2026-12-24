//! # LibraryExtension::Build::Policy::Read_Policy: Read Policy
//!
//! ## Contract
//!
//! - Leaf `Read_Policy` of `LibraryExtension::Build::Policy`; the parent router contract applies.

/// Reads and validates the policy file, refusing a missing file with
/// `Policy_Missing`.
///
/// # Errors
///
/// Returns `Policy_Missing` when the file cannot be read, or the
/// `Policy_Invalid: <reason>` error of `Parse_Policy`.
pub fn Fn(
	WaterDir:&Path,

	Explicit:Option<&Path>,
) -> Result<Vec<Policy_Surface>, String> {
	let Path = Policy_Path::Fn(WaterDir, Explicit);

	let Text = Hosted::File::Read::Fn(&Path)
		.map_err(|_| "Policy_Missing".to_string())?;

	Parse_Policy::Fn(&Text)
}

use std::path::Path;

use super::Parse_Policy;
use super::Policy_Path;
use super::super::Policy::Policy_Surface::Struct as Policy_Surface;
