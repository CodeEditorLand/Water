//! # Node::Test::Build::Support::Repo::Fallback_Execution: Fallback_Execution

//! ## Contract
//!
//! - Leaf `Support::Repo::Fallback_Execution` of `Node::Test::Build`; the
//!   parent router contract applies.

/// The logged `pre_execution.js` source with its setup and tail around filler
/// lines.
pub fn Fn() -> String {

	let mut Text = crate::Support::Repo::Filler::Fn(91);

	Text.push_str(crate::Support::Consts::FALLBACK_EXECUTION_SETUP::Const);

	Text.push_str(&crate::Support::Repo::Filler::Fn(396));

	Text.push_str(crate::Support::Consts::FALLBACK_EXECUTION_TAIL::Const);

	Text
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
