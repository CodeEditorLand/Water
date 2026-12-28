//! # Core::Home::Root: the Water root directory
//!
//! ## Contract
//!
//! - `Fn() -> &'static Path`: returns `Element/Water`, the parent of
//!   `env!("CARGO_MANIFEST_DIR")` (`Element/Water/Core`).
//!
//! ## Limits
//!
//! - Nothing is checked for existence; if `CARGO_MANIFEST_DIR` has no parent,
//!   it falls back to `.`.

/// The `Element/Water` root directory.
pub fn Fn() -> &'static Path {

	Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap_or(Path::new("."))
}

use std::path::Path;
