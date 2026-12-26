//! # Map::Test::Map::Map::Fn_Refuses_Malformed_Dictionary: Fn_Refuses_Malformed_Dictionary
//!
//! ## Contract
//!
//! - Leaf `Map::Fn_Refuses_Malformed_Dictionary` of `Map::Test::Map`; the
//!   parent router contract applies.

/// Proves malformed `Dictionary.json` text is refused as `Dictionary_Missing`.
#[test]
fn Fn() {

	let (Root, WaterDir) = crate::Support::Setup::Fn(Some("not json"));

	assert_eq!(
		Map::Fn(&WaterDir).expect_err("must refuse"),

		"Dictionary_Missing"
	);

	assert!(!crate::Support::Map_Path::Fn(&WaterDir).exists());

	drop(Root);
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use tempfile::TempDir;

use Map::Map;

use Hosted::JSON;
