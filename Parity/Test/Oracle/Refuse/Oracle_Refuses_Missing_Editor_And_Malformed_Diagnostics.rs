//! # Parity::Test::Oracle::Refuse::Oracle_Refuses_Missing_Editor_And_Malformed_Diagnostics: Oracle_Refuses_Missing_Editor_And_Malformed_Diagnostics
//!
//! ## Contract
//!
//! - Leaf `Refuse::Oracle_Refuses_Missing_Editor_And_Malformed_Diagnostics` of
//!   `Parity::Test::Oracle`; the parent router contract applies.

/// Proves a missing Editor and malformed diagnostics refuse.
#[test]
fn Fn() {

	let (_Root, Editor, Water) = crate::Support::Fixture::Fn();

	let Missing = Editor.join("NoSuchEditor");

	let Error = Oracle::Fn::Fn(&Missing, &Water).expect_err("missing editor");

	assert!(Error.contains("Editor_Missing"), "unexpected error: {Error}");

	std::fs::write(Water.join("diagnostics.json"), "{ not json")
		.expect("write malformed diagnostics");

	let Error = Oracle::Fn::Fn(&Editor, &Water).expect_err("bad diagnostics");

	assert!(Error.contains("diagnostics.json"), "unexpected error: {Error}");

	let _ = Path::new(&Error);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Parity::Parity::Oracle;

use Hosted::JSON;
