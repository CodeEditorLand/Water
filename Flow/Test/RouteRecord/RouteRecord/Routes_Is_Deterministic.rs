//! # Flow::Test::RouteRecord::RouteRecord::Routes_Is_Deterministic: Routes_Is_Deterministic
//!
//! ## Contract
//!
//! - Leaf `RouteRecord::Routes_Is_Deterministic` of `Flow::Test::RouteRecord`;
//!   the parent router contract applies.

/// Proves deterministic bytes across repeated runs and distinct directories.
#[test]
fn Fn() {

	let (_Temp_A, Dir_A) = crate::Support::Fixture::Fn();

	let (_Temp_B, Dir_B) = crate::Support::Fixture::Fn();

	let First = Flow::RouteRecord::Fn(&Dir_A).expect("first");

	assert_eq!(First, Flow::RouteRecord::Fn(&Dir_A).expect("second"));

	assert_eq!(First, Flow::RouteRecord::Fn(&Dir_B).expect("other"));

	assert_eq!(
		std::fs::read(Dir_A.join("Routes.json")).expect("bytes A"),

		std::fs::read(Dir_B.join("Routes.json")).expect("bytes B")
	);
}

use std::path::{Path, PathBuf};

use serde_json::Value;

use tempfile::TempDir;
