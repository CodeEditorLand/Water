//! # ResearchKeys::Test::Keys::Refuse::Refuses_Malformed_Ledger: Refuses_Malformed_Ledger
//!
//! ## Contract
//!
//! - Leaf `Refuse::Refuses_Malformed_Ledger` of `ResearchKeys::Test::Keys`; the
//!   parent router contract applies.

/// Proves malformed JSON and a missing field are refused.
#[test]
fn Fn() {

	let Dir = tempfile::tempdir().expect("temp dir");

	std::fs::write(Dir.path().join("Protocol.json"), "not json")
		.expect("write malformed protocol");

	let Error = Keys::Entry::Fn::Fn(Dir.path())
		.expect_err("malformed JSON must refuse");

	assert!(Error.starts_with("Ledger_Malformed:"), "{Error}");

	assert!(Error.contains("Protocol.json"), "{Error}");

	std::fs::write(Dir.path().join("Protocol.json"), "{\"shapeNames\":[]}")
		.expect("write missing field");

	let Error =
		Keys::Entry::Fn::Fn(Dir.path()).expect_err("missing field must refuse");

	assert!(Error.starts_with("Ledger_Malformed:"), "{Error}");

	assert!(Error.contains("shapeMethods"), "{Error}");
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use ResearchKeys::{Keys, Row::Row};
