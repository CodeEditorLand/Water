//! # ResearchKeys::Test::Keys::Refuse::Refuses_Missing_Ledger: Refuses_Missing_Ledger
//!
//! ## Contract
//!
//! - Leaf `Refuse::Refuses_Missing_Ledger` of `ResearchKeys::Test::Keys`; the
//!   parent router contract applies.

/// Proves a missing ledger is refused with `Ledger_Missing`.
#[test]
fn Fn() {

	let Dir = tempfile::tempdir().expect("temp dir");

	let Error = Keys::Entry::Fn::Fn(Dir.path())
		.expect_err("missing ledgers must refuse");

	assert!(Error.starts_with("Ledger_Missing:"), "{Error}");

	assert!(Error.contains("Protocol.json"), "{Error}");
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use ResearchKeys::{Keys, Row::Row};
