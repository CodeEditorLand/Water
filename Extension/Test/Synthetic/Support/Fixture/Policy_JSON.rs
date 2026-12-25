//! # LibraryExtension::Test::Synthetic::Support::Fixture::Policy_JSON: Policy_JSON

//! ## Contract
//!
//! - Leaf `Support::Fixture::Policy_JSON` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// Reads and parses the generated `FuzzSkip.json` of `Out`.
pub fn Fn(Out:&Path) -> serde_json::Value {
	let Text = std::fs::read_to_string(Out.join("FuzzSkip.json"))
		.expect("read FuzzSkip.json");

	serde_json::from_str(&Text).expect("FuzzSkip.json is valid JSON")
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use ::LibraryExtension::{Build, Extension as Compiled, Synthetic};
use ::Schema::Schema::Shape::Model::Struct as Model;
