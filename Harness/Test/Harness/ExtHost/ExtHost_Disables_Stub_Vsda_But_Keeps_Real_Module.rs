//! # Harness::Test::Harness::ExtHost::ExtHost_Disables_Stub_Vsda_But_Keeps_Real_Module: ExtHost_Disables_Stub_Vsda_But_Keeps_Real_Module
//!
//! ## Contract
//!
//! - Leaf `ExtHost::ExtHost_Disables_Stub_Vsda_But_Keeps_Real_Module` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `ExtHost::Disable_Stub_Vsda` moves a stub `vsda` to `vsda.disabled`
/// and keeps a real module.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().unwrap();

	let Vsda = Root.path().join("node_modules/vsda");

	std::fs::create_dir_all(&Vsda).unwrap();

	std::fs::write(Vsda.join("index.js"), "console.log('hello')\n").unwrap();

	ExtHost::Vsda::Disable_Stub_Vsda(Root.path()).unwrap();

	assert!(!Vsda.exists());

	assert!(Root.path().join("node_modules/vsda.disabled").is_dir());

	let Real = tempfile::tempdir().unwrap();

	let RealVsda = Real.path().join("node_modules/vsda");

	std::fs::create_dir_all(&RealVsda).unwrap();

	std::fs::write(
		RealVsda.join("index.js"),
		"exports.validator = class {}; exports.signer = class {};",
	)
	.unwrap();

	ExtHost::Vsda::Disable_Stub_Vsda(Real.path()).unwrap();

	assert!(RealVsda.is_dir());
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
