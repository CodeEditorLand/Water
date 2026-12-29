//! # ResearchKeys::Test::Keys::Generator::Write_Matches_Checked_In_Fixture: Write_Matches_Checked_In_Fixture
//!
//! ## Contract
//!
//! - Leaf `Generator::Write_Matches_Checked_In_Fixture` of
//!   `ResearchKeys::Test::Keys`; the parent router contract applies.

/// Proves `Write` is deterministic and matches the checked-in typed fixture.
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

	assert!(
		!First_Dir.path().join("Keys.json").exists(),
		"Write must not emit a duplicate Keys.json"
	);

	let Rust_First = Hosted::File::Bytes::Fn(&First_Dir.path().join("Keys.rs"))
		.expect("read Keys.rs");

	assert_eq!(
		Rust_First,
		Hosted::File::Bytes::Fn(&Second_Dir.path().join("Keys.rs"))
			.expect("read Keys.rs"),
		"Keys.rs must be deterministic"
	);

	assert_eq!(
		Rust_First,
		Hosted::File::Bytes::Fn(
			&crate::Support::Crate_Root::Fn().join("Keys.rs")
		)
		.expect("checked-in Keys.rs exists"),
		"checked-in Keys.rs must be fresh"
	);

	let Generated = Keys::Entry::Fn::Fn(&Water).expect("generate keys");

	assert_eq!(Fixture::KEYS.len(), First.Total);

	for (Row, Typed) in Generated.iter().zip(Fixture::KEYS.iter()) {
		assert_eq!(Row.Kind, Typed.Kind);

		assert_eq!(Row.Key, Typed.Key);

		assert_eq!(Row.Source, Typed.Source);

		assert_eq!(Row.Shape, Typed.Shape);

		assert_eq!(Row.Method, Typed.Method);

		assert_eq!(Row.Signature, Typed.Signature);

		assert_eq!(Row.Proposed, Typed.Proposed);

		assert_eq!(Row.Gate, Typed.Gate);

		assert_eq!(Row.Provenance, Typed.Provenance);
	}
}

#[path = "../../../Keys.rs"]
mod Fixture;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use ResearchKeys::{Keys, Row::Row};
