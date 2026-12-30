//! # Map::Test::Map::Support::Setup: Setup

//! ## Contract
//!
//! - Leaf `Support::Setup` of `Map::Test::Map`; the parent router contract
//!   applies.

/// Builds a temporary `WaterDir` with an optional `Dictionary.json`.
pub fn Fn(Dictionary:Option<&str>) -> (TempDir, PathBuf) {

	let Root = tempfile::tempdir().expect("temp dir");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(&WaterDir).expect("create WaterDir");

	if let Some(Text) = Dictionary {
		std::fs::write(WaterDir.join("Dictionary.json"), Text)
			.expect("write dictionary");
	}

	(Root, WaterDir)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use tempfile::TempDir;

use Map::Map;

use Hosted::JSON;
