//! # Schema::Test::Schema::Parse::Missing_Languages_Refused: Missing_Languages_Refused
//!
//! ## Contract
//!
//! - Leaf `Parse::Missing_Languages_Refused` of `Schema::Test::Schema`; the
//!   parent router contract applies.

/// Asserts a file without the `languages` object is refused naming it.
#[test]
fn Fn() {
	let Dir = tempfile::tempdir().expect("temp dir");

	let Empty = Dir.path().join("empty.ts");

	std::fs::write(&Empty, "const other = {};\n").expect("write empty fixture");

	let Error = Schema::Parse::Fn(&crate::Support::Real_Features::Fn(), &Empty)
		.expect_err("missing languages object refused");

	assert!(Error.contains("languages"), "{Error}");
}

use std::path::{Path, PathBuf};

use ::Schema::Schema;
