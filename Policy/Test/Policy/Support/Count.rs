//! # Policy::Test::Policy::Support::Count: Count

//! ## Contract
//!
//! - Leaf `Support::Count` of `Policy::Test::Policy`; the parent router contract applies.

use std::path::{Path, PathBuf};

use serde_json::Value;

pub fn Fn(Map:&Value, Key:&str) -> u64 {
	Map.get(Key)
		.and_then(Value::as_u64)
		.unwrap_or_else(|| panic!("count missing: {} in {}", Key, Map))
}
