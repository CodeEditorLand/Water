//! # Events::Test::Events::Ring::In_Memory_Ring_Is_The_Fallback_Without_Store: In_Memory_Ring_Is_The_Fallback_Without_Store
//!
//! ## Contract
//!
//! - Leaf `Ring::In_Memory_Ring_Is_The_Fallback_Without_Store` of
//!   `Events::Test::Events`; the parent router contract applies.

#[test]
fn Fn() {
	::Events::Ring::Armed::Set::Fn(true);

	assert!(::Events::Ring::Armed::Get::Fn());

	let Row_A = crate::Support::Row::Fn("Fallback/A", 3);

	let Row_B = crate::Support::Row::Fn("Fallback/B", 3);

	::Events::Ring::Push::Fn(Row_A.clone()).unwrap();

	::Events::Ring::Push::Fn(Row_B.clone()).unwrap();

	let Rows = ::Events::Ring::Take::Fn().unwrap();

	assert_eq!(Rows.len(), 2);

	assert_eq!(Rows[0].Port, "Fallback/A");

	assert_eq!(Rows[1].Port, "Fallback/B");

	let Text = Serialize::Fn(&Rows).unwrap();

	let Parsed:serde_json::Value = serde_json::from_str(&Text).unwrap();

	assert_eq!(Parsed[0]["Port"], "Fallback/A");

	assert_eq!(Parsed[0]["ArgsBytes"], 10);

	assert!(::Events::Ring::Take::Fn().unwrap().is_empty());
}

use ::Events::{
	Ledger::Durable::{Meta::Struct as Meta, Path, Store::Struct as Store},
	Record::{Row, Serialize},
};
