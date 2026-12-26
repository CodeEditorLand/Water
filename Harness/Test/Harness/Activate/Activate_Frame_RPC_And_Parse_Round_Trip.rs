//! # Harness::Test::Harness::Activate::Activate_Frame_RPC_And_Parse_Round_Trip: Activate_Frame_RPC_And_Parse_Round_Trip
//!
//! ## Contract
//!
//! - Leaf `Activate::Activate_Frame_RPC_And_Parse_Round_Trip` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Activate` frame, RPC request/reply encoding and parsing, and default
/// reply values round-trip.
#[test]
fn Fn() {

	let Frame = Activate::Protocol::Frame::Fn(
		Activate::Contract::Regular::Const,

		7,

		3,

		b"hi",
	);

	assert_eq!(Frame.len(), 13 + 2);

	assert_eq!(Frame[0], Activate::Contract::Regular::Const);

	assert_eq!(u32::from_be_bytes([Frame[1], Frame[2], Frame[3], Frame[4]]), 7);

	assert_eq!(u32::from_be_bytes([Frame[5], Frame[6], Frame[7], Frame[8]]), 3);

	assert_eq!(
		u32::from_be_bytes([Frame[9], Frame[10], Frame[11], Frame[12]]),

		2
	);

	assert_eq!(&Frame[13..], b"hi");

	let Body = Activate::Protocol::RPC_Request::Fn(
		4,

		Activate::Contract::ExtHostWorkspace::Const,

		"$initializeWorkspace",

		&Activate::Data::Workspace_Args::Fn(),
	);

	assert_eq!(Body[0], Activate::Contract::Request::Const);

	assert_eq!(u32::from_be_bytes([Body[1], Body[2], Body[3], Body[4]]), 4);

	let (Req, Proxy, Method) =
		Activate::Protocol::Parse_Request::Fn(&Body).unwrap();

	assert_eq!(Req, 4);

	assert_eq!(Proxy, Activate::Contract::ExtHostWorkspace::Const);

	assert_eq!(Method, "$initializeWorkspace");

	let Reply =
		Activate::Protocol::RPC_Reply_JSON::Fn(4, &serde_json::json!(null));

	assert_eq!(Reply[0], Activate::Contract::Reply::Const);

	assert_eq!(u32::from_be_bytes([Reply[1], Reply[2], Reply[3], Reply[4]]), 4);

	assert_eq!(&Reply[9..], b"null");

	assert_eq!(
		Activate::Protocol::Reply_For::Fn("$initializeExtensionStorage"),

		serde_json::json!(null)
	);

	assert_eq!(
		Activate::Protocol::Reply_For::Fn("$showOpenDialog"),

		serde_json::json!(null)
	);

	assert_eq!(
		Activate::Protocol::Reply_For::Fn("$showSaveDialog"),

		serde_json::json!(null)
	);

	assert_eq!(
		Activate::Protocol::Reply_For::Fn("$checkExists"),

		serde_json::json!(false)
	);

	assert_eq!(
		Activate::Protocol::Reply_For::Fn("$getKeys"),

		serde_json::json!([])
	);

	assert_eq!(
		Activate::Protocol::Reply_For::Fn("$anythingElse"),

		serde_json::json!(null)
	);
}

use std::{
	path::{Path, PathBuf},
	process::{Command, Stdio},
};

use Harness::Harness::{
	Activate,
	CDP,
	Child,
	Environment,
	Events,
	ExtHost,
	Home,
	Launch,
	Live,
	Logs,
	Probe,
	Ready,
	Server,
	Supervisor,
	Synthetic,
	Validate,
};
