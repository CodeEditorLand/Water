//! # Harness::Harness::Stage::Activate::Protocol::Reply_For: Reply For
//!
//! ## Contract
//!
//! - Leaf `Reply_For` of `Harness::Harness::Stage::Activate::Protocol`; the
//!   parent router contract applies.

/// Harmless reply for a `MainThread*` request the harness does not emulate.
pub fn Fn(Method:&str) -> Value {

	match Method {
		"$initializeExtensionStorage"
		| "$getPassword"
		| "$getExtension"
		| "$showOpenDialog"
		| "$showSaveDialog" => Value::Null,

		"$setValue"
		| "$setPassword"
		| "$deletePassword"
		| "$registerCommand"
		| "$unregisterCommand"
		| "$fireCommandActivationEvent"
		| "$onWillActivateExtension"
		| "$onDidActivateExtension"
		| "$publicLog2"
		| "$setPerformanceMarks"
		| "$log"
		| "$flush" => Value::Null,

		"$checkExists" => json!(false),

		"$getKeys" => json!([]),

		_ => Value::Null,
	}
}

use serde_json::{Value, json};
