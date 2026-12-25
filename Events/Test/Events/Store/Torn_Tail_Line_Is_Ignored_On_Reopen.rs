//! # Events::Test::Events::Store::Torn_Tail_Line_Is_Ignored_On_Reopen: Torn_Tail_Line_Is_Ignored_On_Reopen
//!
//! ## Contract
//!
//! - Leaf `Store::Torn_Tail_Line_Is_Ignored_On_Reopen` of
//!   `Events::Test::Events`; the parent router contract applies.

#[test]
fn Fn() {
	let Dir = tempfile::tempdir().unwrap();

	let File = Dir.path().join("Events.redb");

	{
		let mut Store = Store::Open(&File).unwrap();

		let Session =
			Store.Register(&crate::Support::MakeMeta::Fn("pid:1")).unwrap();

		Store.Append(Session, &[crate::Support::Row::Fn("A", 1)]).unwrap();
	}

	let mut Text = std::fs::read_to_string(&File).unwrap();

	Text.push_str("{\"op\":\"event\",\"session\":1,\"seq\":99");

	std::fs::write(&File, Text).unwrap();

	let Store = Store::Open(&File).unwrap();

	assert_eq!(Store.Count_All(), 1);

	assert_eq!(Store.Export().unwrap()[0].Row.Port, "A");
}

use ::Events::{
	Ledger::Durable::{Meta::Struct as Meta, Path, Store::Struct as Store},
	Record::{Row, Serialize},
};
