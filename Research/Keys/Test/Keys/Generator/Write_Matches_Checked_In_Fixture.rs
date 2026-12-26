//! # ResearchKeys::Test::Keys::Generator::Write_Matches_Checked_In_Fixture: Write_Matches_Checked_In_Fixture
//!
//! ## Contract
//!
//! - Leaf `Generator::Write_Matches_Checked_In_Fixture` of
//!   `ResearchKeys::Test::Keys`; the parent router contract applies.

/// Proves `Write` is deterministic and matches the checked-in fixture.
#[test]
fn Fn() {

	let Water = crate::Support::Target::Fn();

	let First_Dir = tempfile::tempdir().expect("temp dir");

	let First =
		Keys::Entry::Write::Fn(&Water, First_Dir.path()).expect("write keys");

	let Second_Dir = tempfile::tempdir().expect("temp dir");

	let Second =
		Keys::Entry::Write::Fn(&Water, Second_Dir.path()).expect("write keys");

	assert_eq!(First.Total, 3665);

	assert_eq!(First.Total, Second.Total);

	assert_eq!(First.Kinds, Second.Kinds);

	assert_eq!(First.Sources, Second.Sources);

	assert_eq!(First.Digest, Second.Digest);

	let JSON_First =
		Hosted::File::Bytes::Fn(&First_Dir.path().join("Keys.json"))
			.expect("read Keys.json");

	assert_eq!(
		JSON_First,

		Hosted::File::Bytes::Fn(&Second_Dir.path().join("Keys.json"))
			.expect("read Keys.json"),

		"Keys.json must be deterministic"
	);

	let Rust_First = Hosted::File::Bytes::Fn(&First_Dir.path().join("Keys.rs"))
		.expect("read Keys.rs");

	assert_eq!(
		Rust_First,

		Hosted::File::Bytes::Fn(&Second_Dir.path().join("Keys.rs"))
			.expect("read Keys.rs"),

		"Keys.rs must be deterministic"
	);

	let Parsed:Vec<Row> = serde_json::from_value(
		Hosted::JSON::Read::Fn(&First_Dir.path().join("Keys.json"))
			.expect("parse Keys.json"),
	)
	.expect("decode rows");

	assert_eq!(Parsed.len(), First.Total);

	assert_eq!(
		JSON_First,

		Hosted::File::Bytes::Fn(
			&crate::Support::Crate_Root::Fn().join("Keys.json")
		)
		.expect("checked-in Keys.json exists"),

		"checked-in Keys.json must be fresh"
	);

	assert_eq!(
		Rust_First,

		Hosted::File::Bytes::Fn(
			&crate::Support::Crate_Root::Fn().join("Keys.rs")
		)
		.expect("checked-in Keys.rs exists"),

		"checked-in Keys.rs must be fresh"
	);
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use ResearchKeys::{Keys, Row::Row};
