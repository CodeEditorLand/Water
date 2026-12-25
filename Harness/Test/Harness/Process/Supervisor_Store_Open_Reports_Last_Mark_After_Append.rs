//! # Harness::Test::Harness::Process::Supervisor_Store_Open_Reports_Last_Mark_After_Append: Supervisor_Store_Open_Reports_Last_Mark_After_Append
//!
//! ## Contract
//!
//! - Leaf `Process::Supervisor_Store_Open_Reports_Last_Mark_After_Append` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Supervisor::Store_Open` reports the last `(session, seq)` mark
/// after rows are appended and the store is reopened.
#[test]
fn Fn() {
	let Dir = tempfile::tempdir().unwrap();

	let (Store, Mark) =
		Supervisor::Store_Open::Fn(Dir.path()).expect("store opens");

	assert!(Mark.is_none());

	let Session = {
		let mut Ledger = Store.lock().unwrap();

		let Session = Ledger
			.Register(&crate::Support::EventMeta::Fn("ws://target/1", "probe"))
			.unwrap();

		Ledger
			.Append(
				Session,
				&[::Events::Record::Row::Struct::From_Value(
					&crate::Support::EventRow::Fn("A", 1),
				)
				.unwrap()],
			)
			.unwrap();

		Session
	};

	drop(Store);

	let (Reopened, Mark) =
		Supervisor::Store_Open::Fn(Dir.path()).expect("store reopens");

	assert_eq!(Mark, Some((Session, 0)));

	assert_eq!(Reopened.lock().unwrap().Count_All(), 1);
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
