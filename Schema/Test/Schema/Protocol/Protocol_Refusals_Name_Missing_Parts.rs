//! # Schema::Test::Schema::Protocol::Protocol_Refusals_Name_Missing_Parts: Protocol_Refusals_Name_Missing_Parts
//!
//! ## Contract
//!
//! - Leaf `Protocol::Protocol_Refusals_Name_Missing_Parts` of
//!   `Schema::Test::Schema`; the parent router contract applies.

/// Asserts missing `MainContext` and missing shape interfaces are refused with
/// the path, shape and channel named.
#[test]
fn Fn() {
	let No_Context = crate::Support::Fixture::Fn("vscode.d.ts");

	let Text = std::fs::read_to_string(&No_Context).expect("dts readable");

	let Error = Schema::Protocol::Parse::Parse::Fn(&Text, &No_Context)
		.expect_err("missing MainContext refused");

	assert!(Error.contains("MainContext"), "{Error}");

	let Missing_Path =
		crate::Support::Fixture::Fn("extHost.protocol.missing.ts");

	let Text =
		std::fs::read_to_string(&Missing_Path).expect("fixture readable");

	let Error = Schema::Protocol::Parse::Parse::Fn(&Text, &Missing_Path)
		.expect_err("missing shape refused");

	assert!(Error.contains("MainThreadMissingShape"), "{Error}");

	assert!(Error.contains("MainThreadMissing"), "{Error}");
}

use std::path::{Path, PathBuf};

use ::Schema::Schema;
