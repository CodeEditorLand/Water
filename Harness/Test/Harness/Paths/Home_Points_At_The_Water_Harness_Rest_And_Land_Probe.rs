//! # Harness::Test::Harness::Paths::Home_Points_At_The_Water_Harness_Rest_And_Land_Probe: Home_Points_At_The_Water_Harness_Rest_And_Land_Probe
//!
//! ## Contract
//!
//! - Leaf `Paths::Home_Points_At_The_Water_Harness_Rest_And_Land_Probe` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Home` paths end at the Water harness, Rest, Land and debug probe
/// locations.
#[test]
fn Fn() {
	assert!(Home::Root::Fn().ends_with("Element/Water/Harness"));

	assert!(Home::Rest::Fn().ends_with("Element/Rest"));

	assert!(Home::Land::Fn().ends_with("Land"));

	assert!(Home::Probe::Fn().ends_with("Target/debug/probe.node"));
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
