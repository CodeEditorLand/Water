//! # Harness::Harness::Process::Server::Tree::Reusable_Tree: Reusable Tree
//!
//! ## Contract
//!
//! - Leaf `Reusable_Tree` of `Harness::Harness::Process::Server::Tree`; the
//!   parent router contract applies.

/// True when `Tree` already holds a runnable server tree: `serve.js` or
/// `out/server-main.js` plus `extensions.manifest.json`.
pub fn Fn(Tree:&Path) -> bool {

	(Tree.join("serve.js").is_file()
		|| Tree.join("out").join("server-main.js").is_file())

		&& Tree.join("extensions.manifest.json").is_file()
}

use std::path::Path;
