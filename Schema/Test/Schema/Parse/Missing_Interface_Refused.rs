//! # Schema::Test::Schema::Parse::Missing_Interface_Refused: Missing_Interface_Refused
//!
//! ## Contract
//!
//! - Leaf `Parse::Missing_Interface_Refused` of `Schema::Test::Schema`; the
//!   parent router contract applies.

/// Asserts a file without `ILanguageFeaturesService` is refused naming the
/// interface.
#[test]
fn Fn() {
	let Dir = tempfile::tempdir().expect("temp dir");

	let Empty = Dir.path().join("empty.ts");

	std::fs::write(&Empty, "export interface Other {}\n")
		.expect("write empty fixture");

	let Error = Schema::Parse::Fn(&Empty, &crate::Support::Real_ExtHost::Fn())
		.expect_err("missing ILanguageFeaturesService refused");

	assert!(Error.contains("ILanguageFeaturesService"), "{Error}");
}

use std::path::{Path, PathBuf};

use ::Schema::Schema;
