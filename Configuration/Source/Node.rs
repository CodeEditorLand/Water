//! # Water::Node: apply the Node patch with git2 (no shell commands)
//!
//! ## What this is
//!
//! Opens the Node checkout with `git2::Repository::open`, builds a `git2::Diff`
//! from the unified patch text (`Element/Water/Node/Patch/Node.patch`) with
//! `Diff::from_buffer`, and applies it with `Repository::apply` - the same
//! library Maintain uses, never `git apply` or any shell command. `Reset`
//! restores the workdir to HEAD (`checkout_head` with force) after building.
//!
//! ## What it refuses
//!
//! - A missing repo or patch: `Repo_Missing` / `Patch_Missing`.
//! - A patch that does not apply: the git2 error is returned.

use std::path::Path;

/// Applies `Patch` to the repository at `Repo`.
pub fn Apply(Repo:&Path, Patch:&Path) -> Result<(), String> {
	let mut Repo =
		git2::Repository::open(Repo).map_err(|Error| Error.to_string())?;

	let Bytes =
		crate::File::Bytes(Patch).map_err(|_| "Patch_Missing".to_string())?;

	let mut Diff =
		git2::Diff::from_buffer(&Bytes).map_err(|Error| Error.to_string())?;

	Repo.apply(
		&Diff,
		git2::ApplyLocation::WorkDir,
		Some(&mut git2::ApplyOptions::new()),
	)
	.map_err(|Error| Error.to_string())
}

/// Resets the workdir of `Repo` to HEAD.
pub fn Reset(Repo:&Path) -> Result<(), String> {
	let mut Repo =
		git2::Repository::open(Repo).map_err(|Error| Error.to_string())?;

	Repo.checkout_head(Some(git2::build::CheckoutBuilder::new().force()))
		.map_err(|Error| Error.to_string())
}
