//! # Harness::Harness::Process::Home::Land: Land
//!
//! ## Contract
//!
//! - Leaf `Land` of `Harness::Harness::Process::Home`; the parent router
//!   contract applies.

/// The Land workspace root: `Core::Home::Root::Fn()` is `Element/Water`, so
/// two parents up is the Land root that owns `Target/`.
pub fn Fn() -> PathBuf {

	Core::Home::Root::Fn()
		.parent()
		.and_then(Path::parent)
		.unwrap_or(Path::new("."))
		.to_path_buf()
}

use std::path::{Path, PathBuf};
