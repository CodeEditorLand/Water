//! # Schema::Test::Schema::Support::Fixture: Fixture

//! ## Contract
//!
//! - Leaf `Support::Fixture` of `Schema::Test::Schema`; the parent router
//!   contract applies.

/// Path to a fixture file under `Test/Fixtures`.
pub fn Fn(Name:&str) -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("Test/Fixtures").join(Name)
}

use std::path::{Path, PathBuf};

use ::Schema::Schema;
