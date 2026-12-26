//! # LibraryExtension::Build::Fn: build the base extension package
//!
//! ## Contract
//!
//! - Leaf `Fn` of `LibraryExtension::Build`; the parent router contract
//!   applies.

/// Writes the base extension package into `Out` from `WaterDir`.
///
/// # Errors
///
/// Returns `Dictionary_Missing`, `Policy_Missing`, `Policy_Invalid: <reason>`,
/// or a file/directory write error.
pub fn Fn(WaterDir:&Path, Out:&Path) -> Result<(), String> {

	Build_Base::Fn(WaterDir, None, Out)
}

use std::path::{Path, PathBuf};

use super::Package::Build_Base;
