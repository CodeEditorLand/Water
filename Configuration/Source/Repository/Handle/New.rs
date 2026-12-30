//! # LibraryWater::Repository::Handle::New: create a repository handle
//!
//! ## Contract
//!
//! - `Struct::New(Root:impl Into<std::path::PathBuf>) -> Struct`: stores `Root`
//!   as a handle without touching the filesystem.
//!
//! ## Limits
//!
//! - Total constructor; it does not create, validate, or lock `Root`.

impl Struct {

	/// Creates a repository handle at `Root`.
	pub fn New(Root:impl Into<std::path::PathBuf>) -> Struct {
		Struct { Root:Root.into() }
	}
}

use super::Struct;
