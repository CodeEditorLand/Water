//! # LibraryExtension::Build::Policy::Policy_Path: Policy Path
//!
//! ## Contract
//!
//! - Leaf `Policy_Path` of `LibraryExtension::Build::Policy`; the parent router
//!   contract applies.

/// Resolves the policy path: explicit when given, otherwise
/// `<WaterDir>/Policy.json`.
pub fn Fn(WaterDir:&Path, Explicit:Option<&Path>) -> PathBuf {

	match Explicit {
		Some(Path) => Path.to_path_buf(),

		None => WaterDir.join("Policy.json"),
	}
}

use std::path::{Path, PathBuf};
