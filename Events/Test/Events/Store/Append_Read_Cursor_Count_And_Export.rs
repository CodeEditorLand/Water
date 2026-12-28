//! # Events::Test::Events::Store::Append_Read_Cursor_Count_And_Export: Append_Read_Cursor_Count_And_Export
//!
//! ## Contract
//!
//! - Leaf `Store::Append_Read_Cursor_Count_And_Export` of
//!   `Events::Test::Events`; the parent router contract applies.

#[test]
fn Fn() {

	let Dir = tempfile::tempdir().unwrap();

	let File = Dir.path().join("Harness").join("Events.redb");

	let mut Store = Store::Open(&File).unwrap();

	let First = Store.Register(&crate::Support::MakeMeta::Fn("pid:1")).unwrap();

	let Second =
		Store.Register(&crate::Support::MakeMeta::Fn("pid:2")).unwrap();

	assert_eq!(First, 1);

	assert_eq!(Second, 2);

	assert_eq!(
		Store
			.Append(
				First,

				&[
					crate::Support::Row::Fn("A", 1),

					crate::Support::Row::Fn("B", 1)
				]
			)
			.unwrap(),

		vec![0, 1]
	);

	Store.Append(First, &[crate::Support::Row::Fn("C", 1)]).unwrap();

	Store.Append(Second, &[crate::Support::Row::Fn("D", 2)]).unwrap();

	assert_eq!(Store.Count(First), 3);

	assert_eq!(Store.Count(Second), 1);

	assert_eq!(Store.Count_All(), 4);

	let Since = Store.Rows_Since(First, 1).unwrap();

	assert_eq!(Since.len(), 2);

	assert_eq!(Since[0].Port, "B");

	assert_eq!(Since[1].Port, "C");

	let (Taken, Next) = Store.Take_Since(First, 0).unwrap();

	assert_eq!(Taken.len(), 3);

	assert_eq!(Next, 3);

	assert_eq!(Store.Cursor(First), 0);

	assert_eq!(Store.Drain(First).unwrap().len(), 3);

	assert_eq!(Store.Cursor(First), 3);

	assert!(Store.Drain(First).unwrap().is_empty());

	Store.Append(First, &[crate::Support::Row::Fn("E", 1)]).unwrap();

	let More = Store.Drain(First).unwrap();

	assert_eq!(More.len(), 1);

	assert_eq!(More[0].Port, "E");

	assert_eq!(Store.Cursor(First), 4);

	let Export = Store.Export().unwrap();

	let Ports:Vec<&str> =
		Export.iter().map(|Event| Event.Row.Port.as_str()).collect();

	assert_eq!(Ports, vec!["A", "B", "C", "E", "D"]);

	assert_eq!(Export[0].Session, First);

	assert_eq!(Export[0].Seq, 0);

	assert_eq!(Export[4].Session, Second);

	let Sessions = Store.Sessions();

	assert_eq!(Sessions.len(), 2);

	assert_eq!(Sessions[0].1.Path, "pid:1");

	assert_eq!(Sessions[1].1.Path, "pid:2");
}

use Events::{
	Ledger::Durable::{Meta::Struct as Meta, Path, Store::Struct as Store},
	Record::{Row, Serialize},
};
