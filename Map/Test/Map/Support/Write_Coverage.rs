//! # Map::Test::Map::Support::Write_Coverage: Write_Coverage

//! ## Contract
//!
//! - Leaf `Support::Write_Coverage` of `Map::Test::Map`; the parent router
//!   contract applies.

/// Writes `<WaterDir>/Coverage.json` with a top-level `observed` array.
pub fn Fn(WaterDir:&Path, Observed:&[&str]) {

	JSON::Write::Fn(
		&WaterDir.join("Coverage.json"),

		&serde_json::json!({ "observed": Observed }),
	)
	.expect("write Coverage.json");
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use tempfile::TempDir;

use Map::Map;

use Hosted::JSON;
