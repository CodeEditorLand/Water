//! # Addon::Store::Ledger::Tests::Record_Then_Drain_Roundtrips_Through_Durable_Store: rows opened, recorded, flushed and drained survive reopen

use super::super::{Drain, Flush, Open, Record};
use super::Support::Row;

/// Rows opened, recorded, flushed and drained through the durable store
/// survive reopen with count and cursor preserved.
#[test]
fn Fn() {
	let Dir = tempfile::tempdir().unwrap();

	let File = Dir.path().join("Harness").join("Events.redb");

	Open::Fn(&File.to_string_lossy()).unwrap();

	Record::Fn(Row::Fn("Addon/A")).unwrap();

	Record::Fn(Row::Fn("Addon/B")).unwrap();

	Flush::Fn().unwrap();

	let First = Drain::Fn().unwrap().expect("store open");

	assert_eq!(First.len(), 2);

	assert_eq!(First[0].Port, "Addon/A");

	assert_eq!(First[1].Port, "Addon/B");

	assert!(Drain::Fn().unwrap().expect("store open").is_empty());

	Record::Fn(Row::Fn("Addon/C")).unwrap();

	let Third = Drain::Fn().unwrap().expect("store open");

	assert_eq!(Third.len(), 1);

	assert_eq!(Third[0].Port, "Addon/C");

	let Reopened =
		Events::Ledger::Durable::Store::Struct::Open(&File).unwrap();

	assert_eq!(Reopened.Count_All(), 3);

	assert_eq!(Reopened.Cursor(1), 3);
}
