//! # LibraryExtension::Test::Synthetic::Support::Model::Expected_Methods: Expected_Methods

//! ## Contract
//!
//! - Leaf `Support::Model::Expected_Methods` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// The `languages.register*Provider` method names of `Model`, in schema order.
pub fn Fn(Model:&Model) -> Vec<String> {

	Model
		.Methods
		.iter()
		.filter(|Method| {
			Method.Namespace == "languages"
				&& Method.Name.starts_with("register")

				&& Method.Name.ends_with("Provider")
		})
		.map(|Method| Method.Name.clone())
		.collect()
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use LibraryExtension::{Build, Extension as Compiled, Synthetic};

use Schema::Schema::Shape::Model::Struct as Model;
