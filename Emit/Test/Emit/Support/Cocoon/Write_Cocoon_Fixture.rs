//! # Emit::Test::Support::Cocoon::Write_Cocoon_Fixture: Writes the minimal Cocoon emitter inputs (Protocol, Policy, Events and corroborated RouteState rows) for three fixture s
//!
//! ## Contract
//!
//! - Leaf `Support::Cocoon::Write_Cocoon_Fixture` of `Emit::Test`; the parent
//!   router contract applies.

/// Writes the minimal Cocoon emitter inputs (Protocol, Policy, Events and
/// corroborated RouteState rows) for three fixture shapes.
pub(crate) fn Fn(WaterDir:&Path) {
	std::fs::create_dir_all(WaterDir.join("Harness")).expect("create Harness");

	std::fs::write(
		WaterDir.join("Protocol.json"),
		r#"{
  "proxyOrder": [
    "MainThreadCommandsShape",
    "MainThreadLanguageModelToolsShape",
    "MainThreadThemingShape"
  ],
  "shapeMethods": {
    "MainThreadCommandsShape": [
      "$executeCommand",
      "$getCommands",
      "$registerCommand"
    ],
    "MainThreadLanguageModelToolsShape": ["$getTools"],
    "MainThreadThemingShape": []
  }
}"#,
	)
	.expect("write protocol");

	std::fs::write(
		WaterDir.join("Policy.json"),

		r#"{
  "surfaces": [
    {"Surface":"ExtHostRPC/MainThreadCommandsShape","Effect":"Read","Strategy":"Fuzz","Skip":false,"Channel":"","Reason":"r","Witness":["w"],"Evidence":["e"]},
    {"Surface":"ExtHostRPC/MainThreadLanguageModelToolsShape","Effect":"Read","Strategy":"Fuzz","Skip":false,"Channel":"","Reason":"r","Witness":["w"],"Evidence":["e"]},
    {"Surface":"ExtHostRPC/MainThreadThemingShape","Effect":"Read","Strategy":"Fuzz","Skip":false,"Channel":"","Reason":"r","Witness":["w"],"Evidence":["e"]}
  ]
}"#,
	)
	.expect("write policy");

	std::fs::write(
		WaterDir.join("Harness/Events.json"),
		r#"{
  "events": [
    {"Port":"ExtHostRPC/MainThreadCommandsShape/$executeCommand"},
    {"Port":"ExtHostRPC/MainThreadChatSkills/$getTools"},
    {"Port":"ExtHostRPC/MainThreadCommandsShape"}
  ]
}"#,
	)
	.expect("write events");

	crate::Support::Cocoon::Write_Cocoon_RouteState::Fn(
		WaterDir,
		&[
			"ExtHostRPC/MainThreadCommandsShape".to_string(),
			"ExtHostRPC/MainThreadLanguageModelToolsShape".to_string(),
			"ExtHostRPC/MainThreadThemingShape".to_string(),
		],
	);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
