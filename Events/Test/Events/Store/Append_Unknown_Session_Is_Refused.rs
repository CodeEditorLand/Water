//! # Events::Test::Events::Store::Append_Unknown_Session_Is_Refused: Append_Unknown_Session_Is_Refused
//!
//! ## Contract
//!
//! - Leaf `Store::Append_Unknown_Session_Is_Refused` of `Events::Test::Events`;
//!   the parent router contract applies.

#[test]
fn Fn() {

	let Dir = tempfile::tempdir().unwrap();

	let mut Store = Store::Open(&Dir.path().join("Events.redb")).unwrap();

	assert_eq!(
		Store.Append(99, &[crate::Support::Row::Fn("A", 1)]).unwrap_err(),

		"Session_Unknown"
	);
}

use Events::{
	Ledger::Durable::{Meta::Struct as Meta, Path, Store::Struct as Store},
	Record::{Row, Serialize},
};
