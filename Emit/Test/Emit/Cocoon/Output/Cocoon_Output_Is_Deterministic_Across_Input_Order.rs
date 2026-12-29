//! # Emit::Test::Cocoon::Output::Cocoon_Output_Is_Deterministic_Across_Input_Order: Checks the Cocoon emitter output is byte-identical when protocol, policy, events and route rows arrive in a different or
//!
//! ## Contract
//!
//! - Leaf `Cocoon::Output::Cocoon_Output_Is_Deterministic_Across_Input_Order`
//!   of `Emit::Test`; the parent router contract applies.

/// Checks the Cocoon emitter output is byte-identical when protocol, policy,
/// events and route rows arrive in a different order.
#[test]
fn Fn() {
	let Root = TempDir::new().expect("temp");

	let Cocoon = Root.path().join("Element/Cocoon");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(&Cocoon).expect("create Cocoon");

	std::fs::create_dir_all(&WaterDir).expect("create Water");

	crate::Support::Cocoon::Write_Cocoon_Fixture::Fn(&WaterDir);

	Emit::Cocoon::Write_Cocoon::Fn(&Cocoon, &WaterDir).expect("emit cocoon");

	let File = Cocoon.join("Configuration/Generated/MainContext.ts");

	let First = std::fs::read_to_string(&File).expect("read MainContext");

	let First_State = crate::Support::State::Files(Root.path(), "Cocoon");

	std::fs::write(
		WaterDir.join("Protocol.json"),
		r#"{
  "proxyOrder": [
    "MainThreadThemingShape",
    "MainThreadLanguageModelToolsShape",
    "MainThreadCommandsShape"
  ],
  "shapeMethods": {
    "MainThreadCommandsShape": [
      "$registerCommand",
      "$getCommands",
      "$executeCommand"
    ],
    "MainThreadLanguageModelToolsShape": ["$getTools"],
    "MainThreadThemingShape": []
  }
}"#,
	)
	.expect("rewrite protocol");

	std::fs::write(
		WaterDir.join("Policy.json"),

		r#"{
  "surfaces": [
    {"Surface":"ExtHostRPC/MainThreadThemingShape","Reason":"r","Witness":["w"],"Evidence":["e"]},
    {"Surface":"ExtHostRPC/MainThreadLanguageModelToolsShape","Reason":"r","Witness":["w"],"Evidence":["e"]},
    {"Surface":"ExtHostRPC/MainThreadCommandsShape","Reason":"r","Witness":["w"],"Evidence":["e"]}
  ]
}"#,
	)
	.expect("rewrite policy");

	std::fs::write(
		WaterDir.join("Harness/Events.json"),
		r#"{
  "events": [
    {"Port":"ExtHostRPC/MainThreadCommandsShape"},
    {"Port":"ExtHostRPC/MainThreadChatSkills/$getTools"},
    {"Port":"ExtHostRPC/MainThreadCommandsShape/$executeCommand"}
  ]
}"#,
	)
	.expect("rewrite events");

	let Route = WaterDir.join("RouteState.json");

	let RouteText = std::fs::read_to_string(&Route).expect("read route");

	let mut Value:serde_json::Value =
		serde_json::from_str(&RouteText).expect("parse route");

	if let Some(Rows) =
		Value.get_mut("surfaces").and_then(|Item| Item.as_array_mut())
	{
		Rows.reverse();
	}

	std::fs::write(
		&Route,
		serde_json::to_string_pretty(&Value).expect("serialize route"),
	)
	.expect("rewrite route");

	Emit::Cocoon::Write_Cocoon::Fn(&Cocoon, &WaterDir).expect("re-emit cocoon");

	assert_eq!(
		First,
		std::fs::read_to_string(&File).expect("read MainContext again"),
		"MainContext.ts must be deterministic across input order"
	);

	assert_eq!(
		First_State,
		crate::Support::State::Files(Root.path(), "Cocoon"),
		"typed emit state must be deterministic across input order"
	);

	assert!(
		!Cocoon.join("Configuration/Generated/.Water_Emit.json").exists(),
		"typed emit state must not write a JSON manifest"
	);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use Emit::Write;
