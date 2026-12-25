//! # Harness::Test::Harness::Events::Events_Assemble_And_Flatten_Drain_Pairs: Events_Assemble_And_Flatten_Drain_Pairs
//!
//! ## Contract
//!
//! - Leaf `Events::Events_Assemble_And_Flatten_Drain_Pairs` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Events::Fn` records context, targets, per-target counts, drain pairs
/// and flattened events including non-JSON text.
#[test]
fn Fn() {
	let Context = Events::Context::Struct {
		Editor:Path::new("/editor"),

		Installed:7,

		Port:9333,

		ServerRoot:Path::new("/server"),

		Synthetic:None,

		WaterDir:Path::new("/water"),
	};

	let Target = vec!["ws://127.0.0.1:9333/devtools/page/1".to_string()];

	let Drained = vec![
		(
			"ws://127.0.0.1:9333/devtools/page/1".to_string(),
			r#"[{"Port":"A"},{"Port":"B"}]"#.to_string(),
		),
		(
			"ws://127.0.0.1:9333/devtools/page/1".to_string(),
			r#"{"error":"boom"}"#.to_string(),
		),
		(
			"ws://127.0.0.1:9333/devtools/page/1".to_string(),
			"not-json".to_string(),
		),
	];

	let Value = Events::Fn::Fn(&Context, &Target, &Drained);

	assert_eq!(Value["port"], 9333);

	assert_eq!(Value["environment"]["installed"], 7);

	assert_eq!(Value["environment"]["role"], "production");

	assert_eq!(Value["synthetic"]["prepared"], false);

	assert_eq!(Value["targets"].as_array().unwrap().len(), 1);

	assert_eq!(Value["drained"].as_array().unwrap().len(), 3);

	assert_eq!(Value["counts"]["ws://127.0.0.1:9333/devtools/page/1"], 4);

	assert_eq!(Value["drained"][0]["count"], 2);

	assert_eq!(Value["events"].as_array().unwrap().len(), 4);

	assert_eq!(Value["events"][0]["Port"], "A");

	assert_eq!(Value["events"][2]["error"], "boom");

	assert_eq!(Value["events"][3], "not-json");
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
