//! # Core::Home: the Water crate's own location
//!
//! ## Contract
//!
//! - `Root() -> &'static Path`: returns `Element/Water`, the parent of
//!   `env!("CARGO_MANIFEST_DIR")` (`Element/Water/Core`).
//! - `Target() -> PathBuf`: returns `<Root>/Target`, the shipped maps and
//!   outputs directory.
//!
//! ## Limits
//!
//! - Nothing is checked for existence; if `CARGO_MANIFEST_DIR` has no parent,
//!   `Root` falls back to `.`.

use std::path::{Path, PathBuf};

/// The `Element/Water` root directory.
pub fn Root() -> &'static Path {

	Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap_or(Path::new("."))
}

/// The `Element/Water/Target` directory holding shipped maps and generated
/// outputs.
pub fn Target() -> PathBuf { Root().join("Target") }
