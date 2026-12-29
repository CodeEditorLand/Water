//! # Emit::Test::Cocoon::Output::Cocoon_Manifest_Cleans_Stale_And_Keeps_Manual_Files: Checks manifest cleanup removes stale generated files and keeps manual ones
//!
//! ## Contract
//!
//! - Leaf `Cocoon::Output::Cocoon_Manifest_Cleans_Stale_And_Keeps_Manual_Files`
//!   of `Emit::Test`; the parent router contract applies.

/// Checks manifest cleanup removes stale generated files and keeps manual ones.
#[test]
fn Fn() {
	let Root = TempDir::new().expect("temp");

	let Cocoon = Root.path().join("Element/Cocoon");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(Cocoon.join("Configuration/Generated"))
		.expect("create generated");

	std::fs::create_dir_all(&WaterDir).expect("create Water");

	crate::Support::Cocoon::Write_Cocoon_Fixture::Fn(&WaterDir);

	let Generated = Cocoon.join("Configuration/Generated");

	crate::Support::State::Seed(
		Root.path(),
		"Cocoon",
		&["MainContext.ts", "Old.ts"],
	);

	std::fs::write(Generated.join("Old.ts"), "old").expect("write old");

	std::fs::write(Generated.join("Manual.ts"), "manual")
		.expect("write manual");

	Emit::Cocoon::Write_Cocoon::Fn(&Cocoon, &WaterDir).expect("emit");

	assert!(!Generated.join("Old.ts").exists());

	assert!(Generated.join("Manual.ts").exists());

	assert!(Generated.join("MainContext.ts").exists());

	assert!(
		!Generated.join(".Water_Emit.json").exists(),
		"typed emit state must not write a JSON manifest"
	);

	assert_eq!(
		crate::Support::State::Files(Root.path(), "Cocoon"),
		vec!["MainContext.ts".to_string()]
	);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use Emit::Write;
