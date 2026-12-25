//! # Emit::Test::Cocoon::Refuse::Cocoon_Refuses_Malformed_Policy_And_Events: Checks the Cocoon emitter refuses malformed Policy and Events artifacts before writing
//!
//! ## Contract
//!
//! - Leaf `Cocoon::Refuse::Cocoon_Refuses_Malformed_Policy_And_Events` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks the Cocoon emitter refuses malformed Policy and Events artifacts
/// before writing.
#[test]
fn Fn() {
	let Root = TempDir::new().expect("temp");

	let Cocoon = Root.path().join("Element/Cocoon");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(&Cocoon).expect("create Cocoon");

	std::fs::create_dir_all(&WaterDir).expect("create Water");

	crate::Support::Cocoon::Write_Cocoon_Fixture::Fn(&WaterDir);

	let Policy = WaterDir.join("Policy.json");

	let Original_Policy =
		std::fs::read_to_string(&Policy).expect("read policy");

	std::fs::write(&Policy, "{ not json").expect("write bad policy");

	let Error = ::Emit::Cocoon::Write_Cocoon::Fn(&Cocoon, &WaterDir)
		.expect_err("must refuse malformed policy");

	assert!(Error.contains("Policy_Invalid:"), "unexpected error: {Error}");

	std::fs::write(
		&Policy,

		r#"{"surfaces":[{"Surface":"ExtHostRPC/MainThreadCommandsShape","Reason":"r","Witness":[],"Evidence":["e"]}]}"#,
	)
	.expect("write policy without witness");

	let Error = ::Emit::Cocoon::Write_Cocoon::Fn(&Cocoon, &WaterDir)
		.expect_err("must refuse missing policy witness");

	assert!(
		Error.contains(
			"Policy_Invalid:witness:ExtHostRPC/MainThreadCommandsShape"
		),
		"unexpected error: {Error}"
	);

	std::fs::write(&Policy, &Original_Policy).expect("restore policy");

	let Events = WaterDir.join("Harness/Events.json");

	let Original_Events =
		std::fs::read_to_string(&Events).expect("read events");

	std::fs::write(&Events, "{ not json").expect("write bad events");

	let Error = ::Emit::Cocoon::Write_Cocoon::Fn(&Cocoon, &WaterDir)
		.expect_err("must refuse malformed events");

	assert!(Error.contains("Events_Invalid:"), "unexpected error: {Error}");

	std::fs::write(&Events, r#"{"events":{}}"#)
		.expect("write bad events shape");

	let Error = ::Emit::Cocoon::Write_Cocoon::Fn(&Cocoon, &WaterDir)
		.expect_err("must refuse events without array");

	assert!(
		Error.contains("Events_Invalid:events"),
		"unexpected error: {Error}"
	);

	std::fs::write(&Events, &Original_Events).expect("restore events");

	assert!(
		!Cocoon.join("Configuration/Generated/MainContext.ts").exists(),
		"malformed inputs must not write MainContext.ts"
	);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
