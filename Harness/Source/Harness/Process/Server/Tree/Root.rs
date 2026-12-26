//! # Harness::Harness::Process::Server::Tree::Root: Root
//!
//! ## Contract
//!
//! - Leaf `Root` of `Harness::Harness::Process::Server::Tree`; the parent
//!   router contract applies.

/// Resolves Rest's `Layout::Default` target into the absolute tree root.
///
/// # Errors
///
/// Returns `Server_Tree_Missing` when the resolved target is not a directory.
pub fn Fn(RestRoot:&Path) -> Result<PathBuf, String> {

	let Paths = Rest::Layout::Default::Fn::Fn();

	let Target = Hosted::File::Canonical::Fn(&RestRoot.join(Paths.Target));

	if !Target.is_dir() {
		return Err("Server_Tree_Missing".into());
	}

	Ok(Target)
}

use std::path::{Path, PathBuf};
