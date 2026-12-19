//! # WaterCore::Home: the Water crate's own location
//!
//! ## What this is
//!
//! Compile-time roots of the Water package (`env!("CARGO_MANIFEST_DIR")` is
//! `Element/Water/Core`; `Root` is `Element/Water`, `Target` is the shipped
//! maps/outputs directory `Element/Water/Target`). Dependants ask WaterCore
//! instead of rebuilding paths from their own manifest directory.
//!
//! ## What it refuses
//!
//! - Nothing: compile-time constants only.

use std::path::{Path, PathBuf};

/// The `Element/Water` root directory.
pub fn Root() -> &'static Path {
	Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap_or(Path::new("."))
}

/// The `Element/Water/Target` directory holding shipped maps and generated
/// outputs.
pub fn Target() -> PathBuf { Root().join("Target") }
