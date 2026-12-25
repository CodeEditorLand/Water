//! # Harness::Test::Harness::Activate::Activate_Config_Data_Has_Empty_Models_And_Scopes: Activate_Config_Data_Has_Empty_Models_And_Scopes
//!
//! ## Contract
//!
//! - Leaf `Activate::Activate_Config_Data_Has_Empty_Models_And_Scopes` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Activate::Data::Config_Data::Fn` has empty contents, keys and
/// overrides for every scope and empty folders/scopes.
#[test]
fn Fn() {
	let Config = Activate::Data::Config_Data::Fn();

	for Key in [
		"defaults",
		"policy",
		"application",
		"userLocal",
		"userRemote",
		"workspace",
	] {
		assert_eq!(Config[Key]["contents"], serde_json::json!({}));

		assert_eq!(Config[Key]["keys"], serde_json::json!([]));

		assert_eq!(Config[Key]["overrides"], serde_json::json!([]));
	}

	assert_eq!(Config["folders"], serde_json::json!([]));

	assert_eq!(Config["configurationScopes"], serde_json::json!([]));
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
