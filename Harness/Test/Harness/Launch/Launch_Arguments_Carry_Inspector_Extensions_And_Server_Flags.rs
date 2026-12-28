//! # Harness::Test::Harness::Launch::Launch_Arguments_Carry_Inspector_Extensions_And_Server_Flags: Launch_Arguments_Carry_Inspector_Extensions_And_Server_Flags
//!
//! ## Contract
//!
//! - Leaf `Launch::Launch_Arguments_Carry_Inspector_Extensions_And_Server_Flags` of `Harness::Test::Harness`; the parent router contract applies.

/// Proves launch arguments carry the inspector, host, extensions, port, token
/// and data flags but not extension-development flags.
#[test]
fn Fn() {

	let Settings = Launch::Settings::Struct {
		Entry:"serve.js".to_string(),

		ExtensionsDir:PathBuf::from("/server/extensions"),

		Environment:Vec::new(),

		LogDir:PathBuf::from("/water/Harness"),

		Port:9333,

		Remove:Vec::new(),

		ServerDataDir:PathBuf::from("/water/Harness/Server/Data"),

		ServerPort:8001,

		UserDataDir:PathBuf::from("/water/Harness/Server/User"),
	};

	let Args = Settings.Arguments();

	assert_eq!(
		Args,

		vec![
			"--inspect=127.0.0.1:9333".to_string(),

			"serve.js".to_string(),

			"--host".to_string(),

			"127.0.0.1".to_string(),

			"--extensions-dir".to_string(),

			"/server/extensions".to_string(),

			"--port".to_string(),

			"8001".to_string(),

			"--without-connection-token".to_string(),

			"--user-data-dir".to_string(),

			"/water/Harness/Server/User".to_string(),

			"--server-data-dir".to_string(),

			"/water/Harness/Server/Data".to_string()
		]
	);

	assert!(!Args.iter().any(|Arg| Arg == "--inspect-extensions"));

	assert!(!Args.iter().any(|Arg| Arg == "--extensionDevelopmentPath"));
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
