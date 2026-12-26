//! # Harness::Harness::Process::Home::Rest: Rest
//!
//! ## Contract
//!
//! - Leaf `Rest` of `Harness::Harness::Process::Home`; the parent router
//!   contract applies.

/// The `Element/Rest` directory: the owner of `Rest::Server::Run::Fn::Fn` and
/// its relative `Layout::Default` paths.
pub fn Fn() -> PathBuf {

	Root::Fn()
		.parent()
		.and_then(Path::parent)
		.unwrap_or(Path::new("."))
		.join("Rest")
}

use std::path::{Path, PathBuf};

use super::Root;
