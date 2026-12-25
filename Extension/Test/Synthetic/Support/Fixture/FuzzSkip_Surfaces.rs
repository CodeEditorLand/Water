//! # LibraryExtension::Test::Synthetic::Support::Fixture::FuzzSkip_Surfaces: FuzzSkip_Surfaces

//! ## Contract
//!
//! - Leaf `Support::Fixture::FuzzSkip_Surfaces` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// `Surface` names of the `FuzzSkip` entries.
pub fn Fn(Value:&serde_json::Value) -> Vec<String> {
	Value["FuzzSkip"]
		.as_array()
		.expect("FuzzSkip array")
		.iter()
		.filter_map(|Each| Each["Surface"].as_str())
		.map(str::to_string)
		.collect()
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use ::LibraryExtension::{Build, Extension as Compiled, Synthetic};
use ::Schema::Schema::Shape::Model::Struct as Model;
