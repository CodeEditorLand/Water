//! # LibraryExtension::Test::Synthetic::Support::Model::Fixture_Schema_Model: Fixture_Schema_Model

//! ## Contract
//!
//! - Leaf `Support::Model::Fixture_Schema_Model` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// Reads the fixture `Schema.json` into a schema model.
pub fn Fn() -> Model {
	serde_json::from_value(
		Hosted::JSON::Read::Fn(&crate::Support::Path::Fixture_Schema::Fn())
			.expect("read fixture Schema.json"),
	)
	.expect("fixture schema model")
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use ::LibraryExtension::{Build, Extension as Compiled, Synthetic};
use ::Schema::Schema::Shape::Model::Struct as Model;
