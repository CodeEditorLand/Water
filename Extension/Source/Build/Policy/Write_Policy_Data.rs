//! # LibraryExtension::Build::Policy::Write_Policy_Data: Write Policy Data
//!
//! ## Contract
//!
//! - Leaf `Write_Policy_Data` of `LibraryExtension::Build::Policy`; the parent
//!   router contract applies.

/// Writes the generated `FuzzSkip.json` beside `extension.js`.
///
/// # Errors
///
/// Returns the write error of `Hosted::JSON::Write`.
pub fn Fn(Out:&Path, Surfaces:&[Policy_Surface]) -> Result<(), String> {

	Hosted::JSON::Write::Fn(
		&Out.join("FuzzSkip.json"),

		&Policy_Value::Fn(Surfaces),
	)
}

use std::path::Path;

use super::{Policy_Surface::Struct as Policy_Surface, Policy_Value};
