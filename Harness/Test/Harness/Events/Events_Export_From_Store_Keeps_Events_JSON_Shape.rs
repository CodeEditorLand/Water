//! # Harness::Test::Harness::Events::Events_Export_From_Store_Keeps_Events_JSON_Shape: Events_Export_From_Store_Keeps_Events_JSON_Shape
//!
//! ## Contract
//!
//! - Leaf `Events::Events_Export_From_Store_Keeps_Events_JSON_Shape` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Harness_Events::From_Store` exports the same JSON shape and keys as
/// `Harness_Events::Fn`.
#[test]
fn Fn() {

	let Dir = tempfile::tempdir().unwrap();

	let mut Store = Events::Ledger::Durable::Store::Struct::Open(
		&Dir.path().join("Events.redb"),
	)
	.unwrap();

	let Session = Store
		.Register(&crate::Support::EventMeta::Fn("ws://target/1", "drain"))
		.unwrap();

	Store
		.Append(
			Session,

			&[
				Events::Record::Row::Struct::From_Value(
					&crate::Support::EventRow::Fn("A", 1),
				)
				.unwrap(),

				Events::Record::Row::Struct::From_Value(
					&crate::Support::EventRow::Fn("B", 1),
				)
				.unwrap(),
			],
		)
		.unwrap();

	let Context = Harness_Events::Context::Struct {
		Editor:Path::new("/editor"),

		Installed:3,

		Port:9229,

		ServerRoot:Path::new("/server"),

		Synthetic:None,

		WaterDir:Path::new("/water"),
	};

	let Target = vec!["ws://target/1".to_string()];

	let Value =
		Harness_Events::From_Store::Fn(&Context, &Target, &Store).unwrap();

	let Expected_Keys = [
		"counts",

		"drained",

		"editor",

		"environment",

		"events",

		"port",

		"serverRoot",

		"synthetic",

		"targets",

		"waterDir",
	];

	let Object = Value.as_object().unwrap();

	assert_eq!(Object.len(), Expected_Keys.len());

	for Key in Expected_Keys {
		assert!(Object.contains_key(Key), "missing key {}", Key);
	}

	assert_eq!(Value["events"].as_array().unwrap().len(), 2);

	assert_eq!(Value["events"][0]["Port"], "A");

	assert_eq!(Value["drained"].as_array().unwrap().len(), 1);

	assert_eq!(Value["drained"][0]["target"], "ws://target/1");

	assert_eq!(Value["targets"].as_array().unwrap().len(), 1);

	assert_eq!(
		Value,

		Harness_Events::Fn::Fn(
			&Context,

			&Target,

			&vec![(
				"ws://target/1".to_string(),

				serde_json::to_string(&vec![
					crate::Support::EventRow::Fn("A", 1),

					crate::Support::EventRow::Fn("B", 1)
				])
				.unwrap(),
			)]
		)
	);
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
	Events as Harness_Events,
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
