//! # Policy::Test::Fixture::Support::Write_Events: Write_Events

//! ## Contract
//!
//! - Leaf `Support::Write_Events` of `Policy::Test::Fixture`; the parent router
//!   contract applies.

pub fn Fn(Out:&Path, Text:&str) {

	let Harness = Out.join("Harness");

	fs::create_dir_all(&Harness).expect("harness dir");

	fs::write(Harness.join("Events.json"), Text).expect("events");
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use serde_json::Value;
