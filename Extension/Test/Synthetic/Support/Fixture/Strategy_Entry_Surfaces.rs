//! # LibraryExtension::Test::Synthetic::Support::Fixture::Strategy_Entry_Surfaces: Strategy_Entry_Surfaces

//! ## Contract
//!
//! - Leaf `Support::Fixture::Strategy_Entry_Surfaces` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// `Surface` names of the entries under `Key` (`Mock` or `Sandbox`).
pub fn Fn(Value:&serde_json::Value, Key:&str) -> Vec<String> {
	Value[Key]
		.as_array()
		.unwrap_or_else(|| panic!("{Key} array"))
		.iter()
		.filter_map(|Each| Each["Surface"].as_str())
		.map(str::to_string)
		.collect()
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use ::LibraryExtension::{Build, Extension as Compiled, Synthetic};
use ::Schema::Schema::Shape::Model::Struct as Model;
