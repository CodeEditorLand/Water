//! # Map::Test::Map::Map::Fn_Refuses_Empty_Surfaces: Fn_Refuses_Empty_Surfaces
//!
//! ## Contract
//!
//! - Leaf `Map::Fn_Refuses_Empty_Surfaces` of `Map::Test::Map`; the parent
//!   router contract applies.

/// Proves an empty `surfaces` list is refused as `Dictionary_Missing`.
#[test]
fn Fn() {

	let (Root, WaterDir) = crate::Support::Setup::Fn(Some("{\"surfaces\":[]}"));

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
