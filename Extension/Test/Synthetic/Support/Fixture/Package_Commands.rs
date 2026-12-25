//! # LibraryExtension::Test::Synthetic::Support::Fixture::Package_Commands: Package_Commands

//! ## Contract
//!
//! - Leaf `Support::Fixture::Package_Commands` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// The `contributes.commands` command names of a generated `package.json`.
pub fn Fn(Package:&serde_json::Value) -> BBTreeSet<String> {
	Package["contributes"]["commands"]
		.as_array()
		.expect("contributes.commands array")
		.iter()
		.filter_map(|Each| Each["command"].as_str())
		.map(str::to_string)
		.collect()
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use ::LibraryExtension::{Build, Extension as Compiled, Synthetic};
use ::Schema::Schema::Shape::Model::Struct as Model;
