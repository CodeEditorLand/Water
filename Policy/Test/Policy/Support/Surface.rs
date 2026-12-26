//! # Policy::Test::Policy::Support::Surface: Surface

//! ## Contract
//!
//! - Leaf `Support::Surface` of `Policy::Test::Policy`; the parent router
//!   contract applies.

pub fn Fn<'a>(Value:&'a Value, Name:&str) -> &'a Value {

	Value["surfaces"]
		.as_array()
		.expect("surfaces array")
		.iter()
		.find(|Row| Row["Surface"].as_str() == Some(Name))
		.unwrap_or_else(|| panic!("surface missing: {}", Name))
}

use std::path::{Path, PathBuf};

use serde_json::Value;
