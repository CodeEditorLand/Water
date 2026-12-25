//! # Harness::Test::Harness::Activate::Activate_Init_Data_Is_Empty_Without_Synthetic_Extension: Activate_Init_Data_Is_Empty_Without_Synthetic_Extension
//!
//! ## Contract
//!
//! - Leaf `Activate::Activate_Init_Data_Is_Empty_Without_Synthetic_Extension`
//!   of `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Activate::Data::Init_Data::Fn` returns empty extension lists and
/// activation events without a synthetic extension.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().unwrap();

	let Data =
		Activate::Data::Init_Data::Fn(Root.path(), Root.path(), None).unwrap();

	assert_eq!(Data["extensions"]["allExtensions"], serde_json::json!([]));

	assert_eq!(Data["extensions"]["myExtensions"], serde_json::json!([]));

	assert_eq!(Data["extensions"]["activationEvents"], serde_json::json!({}));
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
