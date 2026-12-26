//! # Map::Test::Map::Support::Map_Path: Map_Path

//! ## Contract
//!
//! - Leaf `Support::Map_Path` of `Map::Test::Map`; the parent router contract
//!   applies.

/// The map output path `<WaterDir>/Map/Mountain.json`.
pub fn Fn(WaterDir:&Path) -> PathBuf {

	WaterDir.join("Map").join("Mountain.json")
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use tempfile::TempDir;

use Map::Map;

use Hosted::JSON;
