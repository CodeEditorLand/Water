//! # Harness::Harness::Home: the crate's own roots
//!
//! ## Contract
//!
//! - `Root() -> &'static Path`: `Element/Water/Harness` from
//!   `CARGO_MANIFEST_DIR`.
//! - `Rest() -> PathBuf`: the sibling `Element/Rest` root that owns the server
//!   build; `Rest::Layout::Default` places that compiled custom build at
//!   `Element/Rest/Target/Microsoft/VSCode`.
//! - `Land() -> PathBuf`: the Land workspace root, two parents above
//!   `Core::Home::Root()` (`Element/Water`).
//! - `Probe() -> PathBuf`: `<Land>/Target/debug/probe.node`, where `cargo build
//!   -p Addon` leaves the default addon.
//!
//! ## Limits
//!
//! - Pure path derivation: does not check that any returned path exists.
//! - `Rest` and `Land` fall back to `"."` when the expected parent is absent.

use std::path::{Path, PathBuf};

/// The `Element/Water/Harness` root directory.
pub fn Root() -> &'static Path { Path::new(env!("CARGO_MANIFEST_DIR")) }

/// The `Element/Rest` directory: the owner of `Rest::Server::Fn` and its
/// relative `Layout::Default` paths.
pub fn Rest() -> PathBuf {
	Root()
		.parent()
		.and_then(Path::parent)
		.unwrap_or(Path::new("."))
		.join("Rest")
}

/// The Land workspace root: `Core::Home::Root()` is `Element/Water`, so
/// two parents up is the Land root that owns `Target/`.
pub fn Land() -> PathBuf {
	Core::Home::Root()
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
