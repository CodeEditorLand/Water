//! # Events::Test::Events::Support::MakeMeta: MakeMeta

//! ## Contract
//!
//! - Leaf `Support::MakeMeta` of `Events::Test::Events`; the parent router
//!   contract applies.

/// Builds probe session metadata with the given source path.
pub fn Fn(Path:&str) -> Meta {
	Meta {
		Parser:"probe".to_string(),

		Path:Path.to_string(),

		Revision:"1".to_string(),
	}
}

use ::Events::{
	Ledger::Durable::{Meta::Struct as Meta, Path, Store::Struct as Store},
	Record::{Row, Serialize},
};
