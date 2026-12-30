//! # Harness::Test::Harness::Events::Events_Merge_Into_Store_Dedupes_Live_Rows_And_Records_Target: Events_Merge_Into_Store_Dedupes_Live_Rows_And_Records_Target
//!
//! ## Contract
//!
//! - Leaf `Events::Events_Merge_Into_Store_Dedupes_Live_Rows_And_Records_Target` of `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Harness_Events::Merge` dedupes live rows, records the drain target
/// session and persists across reopen.
#[test]
fn Fn() {

	let Dir = tempfile::tempdir().unwrap();

	let File = Dir.path().join("Events.redb");

	let mut Store =
		Events::Ledger::Durable::Store::Struct::Open(&File).unwrap();

	let Live = Store
		.Register(&crate::Support::EventMeta::Fn("pid:9", "probe"))
		.unwrap();

	Store
		.Append(
			Live,

			&[Events::Record::Row::Struct::From_Value(
				&crate::Support::EventRow::Fn("Live", 9),
			)
			.unwrap()],
		)
		.unwrap();

	let Drained = vec![(
		"ws://target/1".to_string(),

		serde_json::to_string(&vec![
			crate::Support::EventRow::Fn("Live", 9),

			crate::Support::EventRow::Fn("OnlyDrain", 9),
		])
		.unwrap(),
	)];

	Harness_Events::Merge::Fn(
		&mut Store,

		None,

		&vec!["ws://target/1".to_string()],

		&Drained,
	)
	.unwrap();

	assert_eq!(Store.Count_All(), 2);

	let Export = Store.Export().unwrap();

	let Ports:Vec<&str> =
		Export.iter().map(|Event| Event.Row.Port.as_str()).collect();

	assert_eq!(Ports, vec!["Live", "OnlyDrain"]);

	let Sessions = Store.Sessions();

	assert_eq!(Sessions.len(), 2);

	assert_eq!(Sessions[1].1.Path, "ws://target/1");

	assert_eq!(Sessions[1].1.Parser, "drain");

	assert_eq!(Store.Count(Sessions[1].0), 1);

	assert_eq!(
		Events::Ledger::Durable::Store::Struct::Open(&File)
			.unwrap()
			.Count_All(),

		2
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
