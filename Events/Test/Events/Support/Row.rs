//! # Events::Test::Events::Support::Row: Row

//! ## Contract
//!
//! - Leaf `Support::Row` of `Events::Test::Events`; the parent router contract
//!   applies.

/// Builds a row with fixed sizes and stack for tests.
pub fn Fn(Port:&str, PID:u64) -> Row::Struct {
	Row::Struct {
		Args:String::new(),

		ArgsBytes:10,

		DurationMS:2,

		Error:false,

		Flow:"flow".to_string(),

		PID,

		Port:Port.to_string(),

		Result:String::new(),

		ResultBytes:20,

		Stack:vec!["A".to_string(), "B".to_string()],
	}
}

use ::Events::{
	Ledger::Durable::{Meta::Struct as Meta, Path, Store::Struct as Store},
	Record::{Row, Serialize},
};
