//! # Schema::Test::Schema::Dts::Missing_VSCode_Dts_Refused: Missing_VSCode_Dts_Refused
//!
//! ## Contract
//!
//! - Leaf `Dts::Missing_VSCode_Dts_Refused` of `Schema::Test::Schema`; the
//!   parent router contract applies.

/// Asserts a missing file and a non-vscode module block are refused.
#[test]
fn Fn() {

	let Dir = tempfile::tempdir().expect("temp dir");

	let Missing = Dir.path().join("missing.d.ts");

	let Error = Schema::Parse::Fn_With_API::Fn(
		&crate::Support::Real_Features::Fn(),

		&crate::Support::Real_ExtHost::Fn(),

		&Missing,
	)
	.expect_err("missing vscode.d.ts refused");

	assert!(Error.contains("missing.d.ts"), "{Error}");

	let Other = Dir.path().join("other.d.ts");

	std::fs::write(&Other, "declare module 'other' {}\n")
		.expect("write other module fixture");

	let Error = Schema::Parse::API::Fn(&Other)
		.expect_err("missing vscode module refused");

	assert!(Error.contains("vscode"), "{Error}");

	let Error = Schema::Parse::Types::Fn(&Missing)
		.expect_err("missing vscode.d.ts types refused");

	assert!(Error.contains("missing.d.ts"), "{Error}");

	let Error = Schema::Parse::Types::Fn(&Other)
		.expect_err("missing vscode module types refused");

	assert!(Error.contains("vscode"), "{Error}");
}

use std::path::{Path, PathBuf};

use Schema::Schema;
