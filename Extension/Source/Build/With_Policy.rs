//! # LibraryExtension::Build::With_Policy: build the base package with explicit policy
//!
//! ## Contract
//!
//! - Leaf `With_Policy` of `LibraryExtension::Build`; the parent router contract applies.

/// Writes the base extension package using an explicit policy path.
///
/// # Errors
///
/// Returns `Dictionary_Missing`, `Policy_Missing`, `Policy_Invalid: <reason>`,
/// or a file/directory write error.
pub fn Fn(
	WaterDir:&Path,

	Policy:&Path,

	Out:&Path,
) -> Result<(), String> {
	Build_Base::Fn(WaterDir, Some(Policy), Out)
}

use std::path::{Path, PathBuf};

use super::Package::Build_Base;
