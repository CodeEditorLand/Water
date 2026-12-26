//! # Emit::Test::RPC::Fn_RPC_Method_Dispatch_Are_Deterministic_And_Refuse_Malformed_Protocol: Checks method/dispatch output is deterministic across row and `Protocol.json` order, and malformed protocol input refuse
//!
//! ## Contract
//!
//! - Leaf `RPC::Fn_RPC_Method_Dispatch_Are_Deterministic_And_Refuse_Malformed_Protocol` of `Emit::Test`; the parent router contract applies.

/// Checks method/dispatch output is deterministic across row and
/// `Protocol.json` order, and malformed protocol input refuses before writes.
#[test]
fn Fn() {

	let Main = "ExtHostRPC/MainThreadCommandsShape";

	let Host = "ExtHostRPC/ExtHostCommandsShape";

	let (RootOne, MountainOne, WaterOne) = crate::Support::Fixture::Setup::Fn(
		&[
			crate::Support::Fixture::Row::Fn(Main, "exact"),

			crate::Support::Fixture::Row::Fn(Host, "exact"),
		],

		Some(&[Main, Host]),
	);

	let (RootTwo, MountainTwo, WaterTwo) = crate::Support::Fixture::Setup::Fn(
		&[
			crate::Support::Fixture::Row::Fn(Host, "exact"),

			crate::Support::Fixture::Row::Fn(Main, "exact"),
		],

		Some(&[Main, Host]),
	);

	crate::Support::Override::Write_Protocol::Fn(
		&WaterOne,

		r#"{"shapeMethods":{"ExtHostCommandsShape":["$registerCommand","$executeCommand"],"MainThreadCommandsShape":["$registerCommand"]}}"#,
	);

	crate::Support::Override::Write_Protocol::Fn(
		&WaterTwo,

		r#"{"shapeMethods":{"MainThreadCommandsShape":["$registerCommand"],"ExtHostCommandsShape":["$executeCommand","$registerCommand"]}}"#,
	);

	assert_eq!(Emit::Emit::Fn(&MountainOne, &WaterOne).expect("emit one"), 7);

	assert_eq!(Emit::Emit::Fn(&MountainTwo, &WaterTwo).expect("emit two"), 7);

	assert_eq!(
		std::fs::read_to_string(
			crate::Support::Override::Generated::Fn(&MountainOne)
				.join("RPC.rs")
		)
		.expect("one rpc"),

		std::fs::read_to_string(
			crate::Support::Override::Generated::Fn(&MountainTwo)
				.join("RPC.rs")
		)
		.expect("two rpc"),

		"RPC method/dispatch tables must be deterministic across input order"
	);

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[crate::Support::Fixture::Row::Fn(Main, "exact")],

		Some(&[Main]),
	);

	crate::Support::Override::Write_Protocol::Fn(&WaterDir, "{ not json");

	let Error = Emit::Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(Error.contains("Protocol_Invalid:"), "unexpected error: {Error}");

	assert!(
		!crate::Support::Override::Generated::Fn(&Mountain).exists(),

		"nothing must be written when Protocol.json is malformed"
	);

	crate::Support::Override::Write_Protocol::Fn(
		&WaterDir,

		r#"{"shapeMethods":[]}"#,
	);

	let Error = Emit::Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(
		Error.contains("Protocol_Invalid:shapeMethods"),

		"unexpected error: {Error}"
	);

	assert!(!crate::Support::Override::Generated::Fn(&Mountain).exists());

	drop(Root);

	drop(RootOne);

	drop(RootTwo);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
