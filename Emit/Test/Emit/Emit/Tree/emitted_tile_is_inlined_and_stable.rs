//! # Emit::Test::Emit::Tree::emitted_tile_is_inlined_and_stable: A generated Rust tile with a single-use binding is written inlined, and a second write leaves the bytes unchanged
//!
//! ## Contract
//!
//! - Leaf `Emit::Tree::emitted_tile_is_inlined_and_stable` of `Emit::Test`; the
//!   parent router contract applies.

/// A generated Rust tile with a single-use binding is written inlined, and a
/// second write leaves the bytes unchanged.
#[test]
fn Fn() {
	let Root = TempDir::new().expect("temp");

	let At = Root.path().join("Tile.rs");

	let Source = "//! tile\npub fn Fn() { let X = 5; g(X); }\n";

	Write::Fn(&At, Source).expect("write");

	let Written = std::fs::read_to_string(&At).expect("read");

	assert!(Written.contains("g(5)"), "got: {Written}");

	assert!(!Written.contains("let X"));

	Write::Fn(&At, Source).expect("again");

	assert_eq!(Written, std::fs::read_to_string(&At).expect("read again"));
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
