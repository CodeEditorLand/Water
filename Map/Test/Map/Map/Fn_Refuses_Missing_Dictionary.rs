//! # Map::Test::Map::Map::Fn_Refuses_Missing_Dictionary: Fn_Refuses_Missing_Dictionary
//!
//! ## Contract
//!
//! - Leaf `Map::Fn_Refuses_Missing_Dictionary` of `Map::Test::Map`; the parent
//!   router contract applies.

/// Proves `Map::Fn` refuses a missing dictionary and writes no map.
#[test]
fn Fn() {

	let (Root, WaterDir) = crate::Support::Setup::Fn(None);

	assert_eq!(
		Map::Fn(&WaterDir).expect_err("must refuse"),

		"Dictionary_Missing"
	);

	assert!(
		!crate::Support::Map_Path::Fn(&WaterDir).exists(),

		"no map may be written without a dictionary"
	);

	drop(Root);
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use tempfile::TempDir;

use Map::Map;

use Hosted::JSON;
