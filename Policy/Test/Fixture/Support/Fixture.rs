//! # Policy::Test::Fixture::Support::Fixture: Fixture

//! ## Contract
//!
//! - Leaf `Support::Fixture` of `Policy::Test::Fixture`; the parent router
//!   contract applies.

pub fn Fn(Name:&str) -> String {

	let Path =
		Path::new(env!("CARGO_MANIFEST_DIR")).join("Test/Fixtures").join(Name);

	fs::read_to_string(&Path)
		.unwrap_or_else(|Error| panic!("fixture {}: {Error}", Path.display()))
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use serde_json::Value;
