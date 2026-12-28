//! # Flow::Test::RouteRecord::RouteRecord::Routes_Resolves_Target_Subdirectory: Routes_Resolves_Target_Subdirectory
//!
//! ## Contract
//!
//! - Leaf `RouteRecord::Routes_Resolves_Target_Subdirectory` of
//!   `Flow::Test::RouteRecord`; the parent router contract applies.

/// Proves the marker resolver writes `Target/Routes.json` when markers live in
/// the `Target` subdirectory.
#[test]
fn Fn() {

	let Temp = tempfile::tempdir().expect("tempdir");

	let Dir = Temp.path().to_path_buf();

	std::fs::create_dir_all(Dir.join("Target")).expect("target dir");

	std::fs::write(Dir.join("Target").join("Policy.json"), "{}")
		.expect("marker");

	Flow::RouteRecord::Fn(&Dir).expect("routes");

	assert!(Dir.join("Target").join("Routes.json").is_file());

	assert!(!Dir.join("Routes.json").is_file());
}

use std::path::{Path, PathBuf};

use serde_json::Value;

use tempfile::TempDir;
