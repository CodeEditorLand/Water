//! # LibraryExtension::Test::Synthetic::Support::Fixture::Fuzzable_Surfaces: Fuzzable_Surfaces

//! ## Contract
//!
//! - Leaf `Support::Fixture::Fuzzable_Surfaces` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// `Fuzzable` surface names, which are plain strings.
pub fn Fn(Value:&serde_json::Value) -> Vec<String> {
	Value["Fuzzable"]
		.as_array()
		.expect("Fuzzable array")
		.iter()
		.filter_map(|Each| Each.as_str())
		.map(str::to_string)
		.collect()
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use ::LibraryExtension::{Build, Extension as Compiled, Synthetic};
use ::Schema::Schema::Shape::Model::Struct as Model;
