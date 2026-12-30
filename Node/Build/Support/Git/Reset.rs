//! # Node::Build::Support::Git::Reset: reset the checkout to HEAD with git2

/// Resets the workdir of `Repo` to HEAD with git2.
pub(in crate::Build) fn Fn(Repo:&Path) -> Result<(), String> {

	let mut Repo =
		git2::Repository::open(Repo).map_err(|Error| Error.to_string())?;

	Repo.checkout_head(Some(git2::build::CheckoutBuilder::new().force()))
		.map_err(|Error| Error.to_string())
}

use std::path::Path;
