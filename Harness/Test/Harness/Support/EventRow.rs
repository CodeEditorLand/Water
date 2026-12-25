//! # Harness::Test::Harness::Support::EventRow: EventRow

//! ## Contract
//!
//! - Leaf `Support::EventRow` of `Harness::Test::Harness`; the parent router
//!   contract applies.

/// Builds one serialized event row for store tests.
pub fn Fn(Port:&str, PID:u32) -> serde_json::Value {
	serde_json::json!({
		"ArgsBytes": 1,
		"DurationMS": 1,
		"Error": false,
		"Flow": "flow",
		"PID": PID,
		"Port": Port,
		"ResultBytes": 1,
		"Stack": ["A"]
	})
}

use std::{
	path::{Path, PathBuf},
	process::{Command, Stdio},
};

use ::Harness::Harness::{
	self,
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
