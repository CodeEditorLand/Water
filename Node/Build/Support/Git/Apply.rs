//! # Node::Build::Support::Git::Apply: apply the Node patch with git2

/// Applies `Patch` to the repository at `Repo` with git2 (never shell git).
pub(in crate::Build) fn Fn(Repo:&Path, Patch:&Path) -> Result<(), String> {

	let mut Repo =
		git2::Repository::open(Repo).map_err(|Error| Error.to_string())?;

	let Bytes =
		std::fs::read(Patch).map_err(|_| "Patch_Missing".to_string())?;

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
