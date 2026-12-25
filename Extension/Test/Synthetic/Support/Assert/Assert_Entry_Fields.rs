//! # LibraryExtension::Test::Synthetic::Support::Assert::Assert_Entry_Fields: Assert_Entry_Fields

//! ## Contract
//!
//! - Leaf `Support::Assert::Assert_Entry_Fields` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// Asserts a strategy entry carries all five string fields.
pub fn Fn(Entry:&serde_json::Value) {
	for Key in ["Surface", "Effect", "Strategy", "Reason", "Channel"] {
		assert!(
			Entry.get(Key).and_then(|Each| Each.as_str()).is_some(),
			"strategy entry missing string field {Key}: {Entry}"
		);
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use ::LibraryExtension::{Build, Extension as Compiled, Synthetic};
use ::Schema::Schema::Shape::Model::Struct as Model;
