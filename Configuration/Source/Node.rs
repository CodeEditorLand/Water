//! # LibraryWater::Node: apply the Node patch with git2 (no shell commands)
//!
//! ## Contract
//!
//! - `Apply(Repo:&Path, Patch:&Path) -> Result<(), String>`: opens `Repo` with
//!   `git2::Repository::open`, reads `Patch` bytes, builds a `git2::Diff` with
//!   `Diff::from_buffer` and applies it to the workdir with `Repository::apply`
//!   (`ApplyLocation::WorkDir`).
//! - `Reset(Repo:&Path) -> Result<(), String>`: restores the workdir of `Repo`
//!   to HEAD with `checkout_head` and a forced checkout builder.
//! - `MUST NOT` invoke `git` or any shell command (mechanism: git2 library
//!   calls only).
//! - Refuses a missing or unreadable `Patch` with `Patch_Missing` (mechanism:
//!   `Result` from `File::Bytes` mapped with `map_err`).
//! - Refuses an unopenable repository or a patch that fails to parse or apply
//!   with the git2 error string (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Does not create or initialise a repository.
//! - Does not verify patch provenance or target paths; forced checkout in
//!   `Reset` discards workdir modifications.

use std::path::Path;

/// Applies `Patch` to the repository at `Repo`.
///
/// # Errors
///
/// Returns `Patch_Missing` when `Patch` cannot be read, or the git2 error
/// string when the repository cannot be opened, the diff cannot be parsed, or
/// the patch cannot be applied.
pub fn Apply(Repo:&Path, Patch:&Path) -> Result<(), String> {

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

/// Resets the workdir of `Repo` to HEAD, discarding workdir changes.
///
/// # Errors
///
/// Returns the git2 error string when the repository cannot be opened or the
/// checkout fails.
pub fn Reset(Repo:&Path) -> Result<(), String> {

	let mut Repo =
		git2::Repository::open(Repo).map_err(|Error| Error.to_string())?;

	Repo.checkout_head(Some(git2::build::CheckoutBuilder::new().force()))
		.map_err(|Error| Error.to_string())
}
