//! # LibraryWater::Node::Reset: reset the workdir to HEAD
//!
//! ## Contract
//!
//! - `Fn(Repo:&Path) -> Result<(), String>`: restores the workdir of `Repo` to
//!   HEAD with `checkout_head` and a forced checkout builder.
//! - Refuses the git2 error string when the repository cannot be opened or the
//!   checkout fails (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Forced checkout discards workdir modifications.

/// Resets the workdir of `Repo` to HEAD, discarding workdir changes.
///
/// # Errors
///
/// Returns the git2 error string when the repository cannot be opened or the
/// checkout fails.
pub fn Fn(Repo:&Path) -> Result<(), String> {

	let mut Repo =
		git2::Repository::open(Repo).map_err(|Error| Error.to_string())?;

	Repo.checkout_head(Some(git2::build::CheckoutBuilder::new().force()))
		.map_err(|Error| Error.to_string())
}

use std::path::Path;
