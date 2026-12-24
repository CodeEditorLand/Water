//! # Harness::Test::Harness::Launch::Launch_Settings_Derive_Extensions_And_Data_Under_Server_And_Water_Dir: Launch_Settings_Derive_Extensions_And_Data_Under_Server_And_Water_Dir
//!
//! ## Contract
//!
//! - Leaf `Launch::Launch_Settings_Derive_Extensions_And_Data_Under_Server_And_Water_Dir` of `Harness::Test::Harness`; the parent router contract applies.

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

/// Proves `Launch::Settings::New` derives extension and user/server data
/// directories under the server and Water roots.
#[test]
fn Fn() {
	let Settings = Launch::Settings::Struct::New(
		Path::new("/server"),
		Path::new("/water"),
		"serve.js",
		9333,
		8001,
	);

	assert_eq!(Settings.ExtensionsDir, PathBuf::from("/server/extensions"));

	assert_eq!(
		Settings.UserDataDir,
		PathBuf::from("/water/Harness/Server/User")
	);

	assert_eq!(
		Settings.ServerDataDir,
		PathBuf::from("/water/Harness/Server/Data")
	);
}
