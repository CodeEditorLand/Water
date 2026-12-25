//! # Harness::Test::Harness::Events::Events_Record_Prepared_Synthetic: Events_Record_Prepared_Synthetic
//!
//! ## Contract
//!
//! - Leaf `Events::Events_Record_Prepared_Synthetic` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Events::Fn` records prepared synthetic extension methods and path.
#[test]
fn Fn() {
	let Prepared = Synthetic::Prepared::Struct {
		Methods:5,

		Path:PathBuf::from("/server/extensions/water-probe"),
	};

	let Context = Events::Context::Struct {
		Editor:Path::new("/editor"),

		Installed:0,

		Port:9229,

		ServerRoot:Path::new("/server"),

		Synthetic:Some(&Prepared),

		WaterDir:Path::new("/water"),
	};

	let Value = Events::Fn::Fn(&Context, &[], &[]);

	assert_eq!(Value["synthetic"]["prepared"], true);

	assert_eq!(Value["synthetic"]["methods"], 5);

	assert_eq!(Value["synthetic"]["path"], "/server/extensions/water-probe");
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
