//! # Emit::Test::Support::Text::Digest_Of: Extracts the 64-hex `DIGEST` literal from generated source
//!
//! ## Contract
//!
//! - Leaf `Support::Text::Digest_Of` of `Emit::Test`; the parent router
//!   contract applies.

/// Extracts the 64-hex `DIGEST` literal from generated source.
pub(crate) fn Fn(Text:&str) -> String {
	crate::Support::Text::Named_Digest::Fn(Text, "DIGEST")
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
