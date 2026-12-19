//! # WaterHarness::Harness::Home: the crate's own roots
//!
//! ## What this is
//!
//! Compile-time roots of this crate (`env!("CARGO_MANIFEST_DIR")` is
//! `Element/Water/Harness`) and the sibling `Element/Rest` root that owns the
//! server build. Dependants ask this module instead of rebuilding paths from
//! their own manifest directory.
//!
//! ## What it refuses
//!
//! - Nothing: compile-time constants and a path derivation only.

use std::path::{Path, PathBuf};

/// The `Element/Water/Harness` root directory.
pub fn Root() -> &'static Path { Path::new(env!("CARGO_MANIFEST_DIR")) }

/// The `Element/Rest` directory: the owner of `Rest::Server::Fn` and its
/// relative `Layout::Default` paths.
pub fn Rest() -> PathBuf {
	let Element =
		Root().parent().and_then(Path::parent).unwrap_or(Path::new("."));

	Element.join("Rest")
}
