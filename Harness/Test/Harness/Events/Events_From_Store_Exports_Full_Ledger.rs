//! # Harness::Test::Harness::Events::Events_From_Store_Exports_Full_Ledger: Events_From_Store_Exports_Full_Ledger
//!
//! ## Contract
//!
//! - Leaf `Events::Events_From_Store_Exports_Full_Ledger` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Harness_Events::From_Store` exports the full durable ledger: every
/// session is grouped by its recorded path, including sessions not named in
/// `Target`, with matching `counts` and flattened `events`.
#[test]
fn Fn() {

	let Dir = tempfile::tempdir().unwrap();

	let mut Store = Events::Ledger::Durable::Store::Struct::Open(
		&Dir.path().join("Events.redb"),
	)
	.unwrap();

	let TargetSession = Store
		.Register(&crate::Support::EventMeta::Fn("ws://target/1", "drain"))
		.unwrap();

	let ExtraSession = Store
		.Register(&crate::Support::EventMeta::Fn("pid:11", "probe"))
		.unwrap();

	Store
		.Append(
			TargetSession,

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

	Store
		.Append(
			ExtraSession,

			&[Events::Record::Row::Struct::From_Value(
				&crate::Support::EventRow::Fn("C", 11),
			)
			.unwrap()],
		)
		.unwrap();

	let Context = Harness_Events::Context::Struct {
		Editor:Path::new("/editor"),

		Installed:0,

		Port:9229,

		ServerRoot:Path::new("/server"),

		Synthetic:None,

		WaterDir:Path::new("/water"),
	};

	let Target = vec!["ws://target/1".to_string()];

	let Value =
		Harness_Events::From_Store::Fn(&Context, &Target, &Store).unwrap();

	let Drained = Value["drained"].as_array().unwrap();

	assert_eq!(Drained.len(), 2);

	assert_eq!(Drained[0]["target"], "ws://target/1");

	assert_eq!(Drained[0]["count"], 2);

	assert_eq!(Drained[0]["events"].as_array().unwrap().len(), 2);

	assert_eq!(Drained[1]["target"], "pid:11");

	assert_eq!(Drained[1]["count"], 1);

	assert_eq!(Drained[1]["events"][0]["Port"], "C");

	assert_eq!(Value["events"].as_array().unwrap().len(), 3);

	assert_eq!(Value["counts"]["ws://target/1"], 2);

	assert_eq!(Value["counts"]["pid:11"], 1);

	assert_eq!(Value["targets"], serde_json::json!(["ws://target/1"]));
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
