//! # Map::Test::Map::Map::Fn_Refuses_Malformed_Coverage: Fn_Refuses_Malformed_Coverage
//!
//! ## Contract
//!
//! - Leaf `Map::Fn_Refuses_Malformed_Coverage` of `Map::Test::Map`; the parent
//!   router contract applies.

/// Proves malformed `Coverage.json` is refused instead of silently ignored.
#[test]
fn Fn() {

	let (Root, WaterDir) =
		crate::Support::Setup::Fn(Some("{\"surfaces\":[\"A/B\"]}"));

	std::fs::write(WaterDir.join("Coverage.json"), "not json")
		.expect("write malformed coverage");

	let Error = Map::Fn(&WaterDir).expect_err("must refuse");

	assert!(Error.starts_with("Coverage_Unreadable:"), "{Error}");

	assert!(!crate::Support::Map_Path::Fn(&WaterDir).exists());

	drop(Root);
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use tempfile::TempDir;

use Map::Map;

use Hosted::JSON;
