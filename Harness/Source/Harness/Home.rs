//! # WaterHarness::Harness::Home: the crate's own roots
//!
//! ## What this is
//!
//! Compile-time roots of this crate (`env!("CARGO_MANIFEST_DIR")` is
//! `Element/Water/Harness`), the sibling `Element/Rest` root that owns the
//! server build, and the Land root that owns `Target/debug/probe.node`.
//! Dependants ask this module instead of rebuilding paths from their own
//! manifest directory.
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

/// The Land workspace root: `WaterCore::Home::Root()` is `Element/Water`, so
/// two parents up is the Land root that owns `Target/`.
pub fn Land() -> PathBuf {
	WaterCore::Home::Root()
		.parent()
		.and_then(Path::parent)
		.unwrap_or(Path::new("."))
		.to_path_buf()
}

/// The default probe addon built by `cargo build -p Addon` at the Land root:
/// `<Land>/Target/debug/probe.node`.
pub fn Probe() -> PathBuf {
	Land().join("Target").join("debug").join("probe.node")
}
