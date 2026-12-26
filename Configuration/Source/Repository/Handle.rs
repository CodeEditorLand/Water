//! # LibraryWater::Repository::Handle: the repository handle
//!
//! ## Contract
//!
//! - `Struct`: repository handle rooted at `Root`.
//! - `New::Fn(Root)`: stores `Root` as a handle without touching the
//!   filesystem.
//!
//! ## Limits
//!
//! - A plain handle; it does not create, validate, or lock `Root`.

#[path = "Handle/New.rs"]
pub mod New;

/// The repository rooted at a directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// Root directory of the Water repository.
	pub Root:std::path::PathBuf,
}
