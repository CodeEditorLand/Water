//! # Emit::Test::Emit::Override::Override_Root_Falls_Back_To_Sibling: Proves `Emit::Emit::Override_Root::Fn` prefers the direct `<WaterDir>/Override/Water` tree, falls back to the sibling `<WaterDir>/
//!
//! ## Contract
//!
//! - Leaf `Emit::Override::Override_Root_Falls_Back_To_Sibling` of
//!   `Emit::Test`; the parent router contract applies.

/// Proves `Emit::Emit::Override_Root::Fn` prefers the direct
/// `<WaterDir>/Override/Water` tree, falls back to the sibling
/// `<WaterDir>/../Override/Water` layout used by the `Target` output, and
/// otherwise returns the direct path.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("temp dir");

	let WaterDir = Root.path().join("Water");

	let Direct = WaterDir.join("Override").join("Water");

	let Sibling = Root.path().join("Override").join("Water");

	assert_eq!(
		::Emit::Emit::Override_Root::Fn(&WaterDir),
		Direct,
		"missing trees resolve to the direct path"
	);

	std::fs::create_dir_all(&Sibling).expect("create sibling override tree");

	assert_eq!(
		::Emit::Emit::Override_Root::Fn(&WaterDir),
		Sibling,
		"sibling override tree is used when the direct tree is absent"
	);

	std::fs::create_dir_all(&Direct).expect("create direct override tree");

	assert_eq!(
		::Emit::Emit::Override_Root::Fn(&WaterDir),
		Direct,
		"direct override tree wins over the sibling"
	);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
