//! # Node::Test::Build::Support::Repo::Fallback_Realm: Fallback_Realm

//! ## Contract
//!
//! - Leaf `Support::Repo::Fallback_Realm` of `Node::Test::Build`; the parent
//!   router contract applies.

/// The logged realm source placed after 212 filler lines.
pub fn Fn() -> String {

	let mut Text = crate::Support::Repo::Filler::Fn(212);

	Text.push_str(crate::Support::Consts::FALLBACK_REALM::Const);

	Text
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
