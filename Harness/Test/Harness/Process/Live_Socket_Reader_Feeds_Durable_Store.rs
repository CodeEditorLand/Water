//! # Harness::Test::Harness::Process::Live_Socket_Reader_Feeds_Durable_Store: Live_Socket_Reader_Feeds_Durable_Store
//!
//! ## Contract
//!
//! - Leaf `Process::Live_Socket_Reader_Feeds_Durable_Store` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves the live Unix-socket reader feeds rows into the durable store and
/// removes the socket on stop.
#[cfg(unix)]
#[tokio::test]
async fn Fn() {
	let Dir = tempfile::tempdir().unwrap();

	let Store = Arc::new(Mutex::new(
		::Events::Ledger::Durable::Store::Struct::Open(
			&Dir.path().join("Events.redb"),
		)
		.unwrap(),
	));

	let mut Guard = Live::Start::Fn(Dir.path(), Store.clone()).unwrap();

	let Socket = Live::Socket::Fn(Dir.path());

	let Meta = crate::Support::EventMeta::Fn("pid:11", "probe");

	let Row = ::Events::Record::Row::Struct::From_Value(
		&crate::Support::EventRow::Fn("Socket/A", 11),
	)
	.unwrap();

	let Line = ::Events::Socket::Live::Encode::Fn(11, &Meta, &Row);

	let mut Stream = tokio::net::UnixStream::connect(&Socket).await.unwrap();

	Stream.write_all(Line.as_bytes()).await.unwrap();

	Stream.shutdown().await.unwrap();

	let Deadline =
		std::time::Instant::now() + std::time::Duration::from_secs(2);

	loop {
		if Store.lock().unwrap().Count_All() == 1 {
			break;
		}

		if std::time::Instant::now() >= Deadline {
			panic!("live socket row never reached the durable store");
		}

		tokio::time::sleep(std::time::Duration::from_millis(20)).await;
	}

	let Ledger = Store.lock().unwrap();

	assert_eq!(Ledger.Export().unwrap()[0].Row.Port, "Socket/A");

	assert_eq!(Ledger.Sessions()[0].1.Path, "pid:11");

	drop(Ledger);

	Guard.Stop();

	assert!(!Socket.exists());

	use std::sync::{Arc, Mutex};

	use tokio::io::AsyncWriteExt;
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
