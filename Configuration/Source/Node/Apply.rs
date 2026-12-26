//! # LibraryWater::Node::Apply: apply a patch to the workdir
//!
//! ## Contract
//!
//! - `Fn(Repo:&Path, Patch:&Path) -> Result<(), String>`: opens `Repo` with
//!   `git2::Repository::open`, reads `Patch` bytes, builds a `git2::Diff` with
//!   `Diff::from_buffer` and applies it to the workdir with `Repository::apply`
//!   (`ApplyLocation::WorkDir`).
//! - Refuses a missing or unreadable `Patch` with `Patch_Missing` and an
//!   unopenable repository or a patch that fails to parse or apply with the
//!   git2 error string (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Does not create or initialise a repository; does not verify patch
//!   provenance or target paths.

/// Applies `Patch` to the repository at `Repo`.
///
/// # Errors
///
/// Returns `Patch_Missing` when `Patch` cannot be read, or the git2 error
/// string when the repository cannot be opened, the diff cannot be parsed, or
/// the patch cannot be applied.
pub fn Fn(Repo:&Path, Patch:&Path) -> Result<(), String> {

	let mut Repo =
		git2::Repository::open(Repo).map_err(|Error| Error.to_string())?;

	let Bytes = Hosted::File::Bytes::Fn(Patch)
		.map_err(|_| "Patch_Missing".to_string())?;

	let mut Diff =
		git2::Diff::from_buffer(&Bytes).map_err(|Error| Error.to_string())?;

	Repo.apply(
		&Diff,

		git2::ApplyLocation::WorkDir,

		Some(&mut git2::ApplyOptions::new()),
	)
	.map_err(|Error| Error.to_string())
}

use std::path::Path;
