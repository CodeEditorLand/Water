//! # Events::Test::Events::Store::Reopen_Keeps_Session_Events_Cursor_And_Appends_Next_Seq: Reopen_Keeps_Session_Events_Cursor_And_Appends_Next_Seq
//!
//! ## Contract
//!
//! - Leaf `Store::Reopen_Keeps_Session_Events_Cursor_And_Appends_Next_Seq` of
//!   `Events::Test::Events`; the parent router contract applies.

#[test]
fn Fn() {

	let Dir = tempfile::tempdir().unwrap();

	let File = Dir.path().join("Events.redb");

	let Session;

	{
		let mut Store = Store::Open(&File).unwrap();

		Session =
			Store.Register(&crate::Support::MakeMeta::Fn("pid:7")).unwrap();

		Store
			.Append(
				Session,

				&[
					crate::Support::Row::Fn("A", 7),

					crate::Support::Row::Fn("B", 7),
				],
			)
			.unwrap();

		Store.Drain(Session).unwrap();
	}

	let mut Store = Store::Open(&File).unwrap();

	assert_eq!(Store.Count(Session), 2);

	assert_eq!(Store.Cursor(Session), 2);

	assert_eq!(
		Store.Append(Session, &[crate::Support::Row::Fn("C", 7)]).unwrap(),

		vec![2]
	);

	let Drained = Store.Drain(Session).unwrap();

	assert_eq!(Drained.len(), 1);

	assert_eq!(Drained[0].Port, "C");

	assert_eq!(
		Store.Register(&crate::Support::MakeMeta::Fn("pid:8")).unwrap(),

		Session + 1
	);
}

use Events::{
	Ledger::Durable::{Meta::Struct as Meta, Path, Store::Struct as Store},
	Record::{Row, Serialize},
};
