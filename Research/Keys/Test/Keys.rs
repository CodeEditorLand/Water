//! # ResearchKeys::Test::Keys: generator determinism, counts and refusals
//!
//! ## Contract
//!
//! - `Keys_Deterministic_And_Counts`: proves the real `Target` ledgers yield
//!   one sorted deterministic row set with the exact kind counts and research
//!   provenance/gate on every row.
//! - `Write_Matches_Checked_In_Fixture`: proves `Keys.json` and `Keys.rs` are
//!   byte-identical across runs and match the checked-in research fixture.
//! - `Refuses_Missing_And_Malformed_Ledgers`: proves missing and malformed
//!   ledgers are refused with `Ledger_Missing` / `Ledger_Malformed`.
//!
//! ## Limits
//!
//! - Reads the existing Water `Target` ledgers; it does not parse VS Code
//!   TypeScript or run the live harness.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ResearchKeys::Keys;
use ResearchKeys::Row::Row;

/// The Water `Target` directory holding the existing ledgers.
fn Target() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../..")
		.join("Target")
}

/// The research crate root where the checked-in fixture lives.
fn Crate_Root() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Counts rows by `Kind`.
fn Kinds(Rows:&[Row]) -> BTreeMap<String, usize> {
	let mut Out = BTreeMap::new();

	for Row in Rows {
		*Out.entry(Row.Kind.clone()).or_insert(0) += 1;
	}

	Out
}

/// Proves the generator is deterministic and reports exact ledger counts.
#[test]
fn Keys_Deterministic_And_Counts() {
	let Water = Target();

	let First = Keys::Fn(&Water).expect("generate keys");

	let Second = Keys::Fn(&Water).expect("regenerate keys");

	assert_eq!(First, Second, "generator must be deterministic");

	assert!(
		First.windows(2).all(|Pair| Pair[0] <= Pair[1]),
		"rows must be sorted deterministically"
	);

	assert_eq!(First.len(), 3661, "total row count");

	let Counts = Kinds(&First);

	for (Kind, Expected) in [
		("RPC/Shape", 173usize),
		("RPC/Proxy", 89),
		("RPC/Register", 114),
		("RPC/Event", 101),
		("RPC/Method", 848),
		("API/Type", 799),
		("API/Function", 150),
		("API/Provider", 35),
		("Dictionary/Surface", 401),
		("Policy/Surface", 550),
		("Map/Tile", 401),
	] {
		assert_eq!(
			Counts.get(Kind).copied().unwrap_or(0),
			Expected,
			"kind {Kind}"
		);
	}

	for Row in &First {
		assert_eq!(Row.Provenance, "source-key");
		assert_eq!(Row.Gate, "Research/Keys");
		assert!(Row.Source.starts_with("Target/"));
		assert!(!Row.Proposed);
	}
}

/// Proves `Write` is deterministic and matches the checked-in fixture.
#[test]
fn Write_Matches_Checked_In_Fixture() {
	let Water = Target();

	let First_Dir = tempfile::tempdir().expect("temp dir");

	let First = Keys::Write(&Water, First_Dir.path()).expect("write keys");

	let Second_Dir = tempfile::tempdir().expect("temp dir");

	let Second = Keys::Write(&Water, Second_Dir.path()).expect("write keys");

	assert_eq!(First.Total, 3661);
	assert_eq!(First.Total, Second.Total);
	assert_eq!(First.Kinds, Second.Kinds);
	assert_eq!(First.Sources, Second.Sources);
	assert_eq!(First.Digest, Second.Digest);

	let Json_First = Hosted::File::Bytes(&First_Dir.path().join("Keys.json"))
		.expect("read Keys.json");

	let Json_Second = Hosted::File::Bytes(&Second_Dir.path().join("Keys.json"))
		.expect("read Keys.json");

	assert_eq!(Json_First, Json_Second, "Keys.json must be deterministic");

	let Rust_First = Hosted::File::Bytes(&First_Dir.path().join("Keys.rs"))
		.expect("read Keys.rs");

	let Rust_Second = Hosted::File::Bytes(&Second_Dir.path().join("Keys.rs"))
		.expect("read Keys.rs");

	assert_eq!(Rust_First, Rust_Second, "Keys.rs must be deterministic");

	let Parsed:Vec<Row> = serde_json::from_value(
		Hosted::JSON::Read(&First_Dir.path().join("Keys.json"))
			.expect("parse Keys.json"),
	)
	.expect("decode rows");

	assert_eq!(Parsed.len(), First.Total);

	let Checked_Json = Hosted::File::Bytes(&Crate_Root().join("Keys.json"))
		.expect("checked-in Keys.json exists");

	let Checked_Rust = Hosted::File::Bytes(&Crate_Root().join("Keys.rs"))
		.expect("checked-in Keys.rs exists");

	assert_eq!(
		Json_First, Checked_Json,
		"checked-in Keys.json must be fresh"
	);

	assert_eq!(
		Rust_First, Checked_Rust,
		"checked-in Keys.rs must be fresh"
	);
}

/// Proves a missing ledger is refused with `Ledger_Missing`.
#[test]
fn Refuses_Missing_Ledger() {
	let Dir = tempfile::tempdir().expect("temp dir");

	let Error = Keys::Fn(Dir.path()).expect_err("missing ledgers must refuse");

	assert!(Error.starts_with("Ledger_Missing:"), "{Error}");

	assert!(Error.contains("Protocol.json"), "{Error}");
}

/// Proves malformed JSON and a missing field are refused.
#[test]
fn Refuses_Malformed_Ledger() {
	let Dir = tempfile::tempdir().expect("temp dir");

	std::fs::write(Dir.path().join("Protocol.json"), "not json")
		.expect("write malformed protocol");

	let Error = Keys::Fn(Dir.path()).expect_err("malformed JSON must refuse");

	assert!(Error.starts_with("Ledger_Malformed:"), "{Error}");

	assert!(Error.contains("Protocol.json"), "{Error}");

	std::fs::write(
		Dir.path().join("Protocol.json"),
		"{\"shapeNames\":[]}",
	)
	.expect("write missing field");

	let Error = Keys::Fn(Dir.path()).expect_err("missing field must refuse");

	assert!(Error.starts_with("Ledger_Malformed:"), "{Error}");

	assert!(Error.contains("shapeMethods"), "{Error}");
}

/// Keeps the unused `Path` import meaningful for future path helpers.
#[allow(dead_code)]
fn _Path(_:&Path) {}
