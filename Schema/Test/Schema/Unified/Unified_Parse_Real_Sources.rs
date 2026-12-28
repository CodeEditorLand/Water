//! # Schema::Test::Schema::Unified::Unified_Parse_Real_Sources: Unified_Parse_Real_Sources
//!
//! ## Contract
//!
//! - Leaf `Unified::Unified_Parse_Real_Sources` of `Schema::Test::Schema`; the
//!   parent router contract applies.

/// Asserts `Unified::Parse::Fn` returns the same model and protocol as the
/// owning modules and refuses a missing protocol source.
#[test]
fn Fn() {

	let Protocol_Path = crate::Support::Real_Protocol::Fn();

	let Unified = Schema::Unified::Parse::Fn(
		&crate::Support::Real_Features::Fn(),

		&crate::Support::Real_ExtHost::Fn(),

		&crate::Support::Real_Dts::Fn(),

		&Protocol_Path,
	)
	.expect("unified parse succeeds");

	let Model = Schema::Parse::Fn_With_API::Fn(
		&crate::Support::Real_Features::Fn(),

		&crate::Support::Real_ExtHost::Fn(),

		&crate::Support::Real_Dts::Fn(),
	)
	.expect("model parses");

	let Text =
		std::fs::read_to_string(&Protocol_Path).expect("protocol readable");

	let Protocol = Schema::Protocol::Parse::Parse::Fn(&Text, &Protocol_Path)
		.expect("protocol parses");

	assert_eq!(Unified.Model, Model);

	assert_eq!(Unified.Protocol, Protocol);

	assert_eq!(Unified.Model.API.len(), 156);

	assert_eq!(Unified.Protocol.Channels.len(), 89);

	let Methods:usize = Unified
		.Protocol
		.Channels
		.values()
		.map(|Channel| Channel.Methods.len())
		.sum();

	assert_eq!(Methods, 565);

	let Dir = tempfile::tempdir().expect("temp dir");

	let Missing = Dir.path().join("no-protocol.ts");

	let Error = Schema::Unified::Parse::Fn(
		&crate::Support::Real_Features::Fn(),

		&crate::Support::Real_ExtHost::Fn(),

		&crate::Support::Real_Dts::Fn(),

		&Missing,
	)
	.expect_err("missing protocol refused");

	assert!(Error.contains("no-protocol.ts"), "{Error}");
}

use std::path::{Path, PathBuf};

use Schema::Schema;
