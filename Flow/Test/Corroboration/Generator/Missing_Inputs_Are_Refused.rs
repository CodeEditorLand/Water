//! # Flow::Test::Corroboration::Generator::Missing_Inputs_Are_Refused: Missing_Inputs_Are_Refused
//!
//! ## Contract
//!
//! - Leaf `Generator::Missing_Inputs_Are_Refused` of
//!   `Flow::Test::Corroboration`; the parent router contract applies.

/// Proves missing `Coverage.json` and missing events are refused.
#[test]
fn Fn() {

	let Temp = tempfile::tempdir().expect("tempdir");

	let Error =
		Corroboration::Fn::Fn(Temp.path()).expect_err("missing coverage");

	assert!(Error.contains("Coverage_Unreadable"), "{Error}");

	let (_Temp, Dir) = crate::Support::Fixture::Fn();

	std::fs::remove_file(Dir.join("Harness").join("Events.json"))
		.expect("remove events");

	let Error = Corroboration::Fn::Fn(&Dir).expect_err("missing events");

	assert!(Error.contains("Events_Missing"), "{Error}");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Corroboration, RouteState};
