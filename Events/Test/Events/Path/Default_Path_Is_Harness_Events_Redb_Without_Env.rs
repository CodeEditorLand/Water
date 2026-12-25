//! # Events::Test::Events::Path::Default_Path_Is_Harness_Events_Redb_Without_Env: Default_Path_Is_Harness_Events_Redb_Without_Env
//!
//! ## Contract
//!
//! - Leaf `Path::Default_Path_Is_Harness_Events_Redb_Without_Env` of
//!   `Events::Test::Events`; the parent router contract applies.

#[test]
fn Fn() {
	let Dir = tempfile::tempdir().unwrap();

	if ::Events::Ledger::Durable::Env::Fn().is_none() {
		assert_eq!(
			Path::Fn(Dir.path()),
			Dir.path().join("Harness").join("Events.redb")
		);
	}
}

use ::Events::{
	Ledger::Durable::{Meta::Struct as Meta, Path, Store::Struct as Store},
	Record::{Row, Serialize},
};
