//! # Emit::Test::Cocoon::Refuse::Cocoon_Refuses_Malformed_Protocol_And_RouteState: Checks the Cocoon emitter refuses malformed Protocol and RouteState artifacts, missing corroboration and duplicate rows
//!
//! ## Contract
//!
//! - Leaf `Cocoon::Refuse::Cocoon_Refuses_Malformed_Protocol_And_RouteState` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks the Cocoon emitter refuses malformed Protocol and RouteState
/// artifacts, missing corroboration and duplicate rows before writing.
#[test]
fn Fn() {
	let Root = TempDir::new().expect("temp");

	let Cocoon = Root.path().join("Element/Cocoon");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(&Cocoon).expect("create Cocoon");

	std::fs::create_dir_all(&WaterDir).expect("create Water");

	crate::Support::Cocoon::Write_Cocoon_Fixture::Fn(&WaterDir);

	let Protocol = WaterDir.join("Protocol.json");

	let Original_Protocol =
		std::fs::read_to_string(&Protocol).expect("read protocol");

	std::fs::write(&Protocol, "{ not json").expect("write bad protocol");

	let Error = ::Emit::Cocoon::Write_Cocoon::Fn(&Cocoon, &WaterDir)
		.expect_err("must refuse malformed protocol");

	assert!(Error.contains("Protocol_Invalid:"), "unexpected error: {Error}");

	std::fs::write(
		&Protocol,

		r#"{"proxyOrder":["MainThreadCommandsShape","MainThreadCommandsShape"],"shapeMethods":{"MainThreadCommandsShape":[]}}"#,
	)
	.expect("write duplicate shape protocol");

	let Error = ::Emit::Cocoon::Write_Cocoon::Fn(&Cocoon, &WaterDir)
		.expect_err("must refuse duplicate protocol shape");

	assert!(
		Error.contains("Protocol_Invalid:duplicate:MainThreadCommandsShape"),
		"unexpected error: {Error}"
	);

	std::fs::write(
		&Protocol,

		r#"{"proxyOrder":["MainThreadCommandsShape"],"shapeMethods":{"MainThreadCommandsShape":["$getCommands","$getCommands"]}}"#,
	)
	.expect("write duplicate method protocol");

	let Error = ::Emit::Cocoon::Write_Cocoon::Fn(&Cocoon, &WaterDir)
		.expect_err("must refuse duplicate protocol method");

	assert!(
		Error.contains(
			"Protocol_Invalid:duplicate_method:MainThreadCommandsShape"
		),
		"unexpected error: {Error}"
	);

	std::fs::write(
		&Protocol,

		r#"{"proxyOrder":["MainThreadCommandsShape"],"shapeMethods":{"MainThreadCommandsShape":["getCommands"]}}"#,
	)
	.expect("write non-dollar protocol method");

	let Error = ::Emit::Cocoon::Write_Cocoon::Fn(&Cocoon, &WaterDir)
		.expect_err("must refuse non-dollar protocol method");

	assert!(
		Error.contains("Protocol_Invalid:method:MainThreadCommandsShape"),
		"unexpected error: {Error}"
	);

	std::fs::write(&Protocol, &Original_Protocol).expect("restore protocol");

	let Route = WaterDir.join("RouteState.json");

	let Original_Route = std::fs::read_to_string(&Route).expect("read route");

	std::fs::write(&Route, "{ not json").expect("write bad route");

	let Error = ::Emit::Cocoon::Write_Cocoon::Fn(&Cocoon, &WaterDir)
		.expect_err("must refuse malformed route");

	assert!(Error.contains("RouteState_Invalid:"), "unexpected error: {Error}");

	std::fs::write(
		&Route,
		Original_Route
			.replace("\"Corroboration\": {", "\"Ignored_Corroboration\": {"),
	)
	.expect("write route without corroboration");

	let Error = ::Emit::Cocoon::Write_Cocoon::Fn(&Cocoon, &WaterDir)
		.expect_err("must refuse missing corroboration object");

	assert!(
		Error.contains(
			"RouteState_Invalid:corroboration:ExtHostRPC/MainThreadCommandsShape"
		),
		"unexpected error: {Error}"
	);

	std::fs::write(
		&Route,
		Original_Route
			.replace("\"Witness\": \"fixture witness\"", "\"Witness\": \"\""),
	)
	.expect("write route without witness");

	let Error = ::Emit::Cocoon::Write_Cocoon::Fn(&Cocoon, &WaterDir)
		.expect_err("must refuse empty corroboration witness");

	assert!(
		Error.contains(
			"RouteState_Invalid:witness:ExtHostRPC/MainThreadCommandsShape"
		),
		"unexpected error: {Error}"
	);

	std::fs::write(
		&Route,
		Original_Route
			.replace("\"Independent\": true", "\"Independent\": false"),
	)
	.expect("write route not independent");

	let Error = ::Emit::Cocoon::Write_Cocoon::Fn(&Cocoon, &WaterDir)
		.expect_err("must refuse non-independent corroboration");

	assert!(
		Error.contains(
			"RouteState_Invalid:non_product:ExtHostRPC/MainThreadCommandsShape"
		),
		"unexpected error: {Error}"
	);

	std::fs::write(&Route, &Original_Route).expect("restore route");

	assert!(
		!Cocoon.join("Configuration/Generated/MainContext.ts").exists(),
		"malformed inputs must not write MainContext.ts"
	);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
