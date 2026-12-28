//! # Flow::Test::RouteState::Inputs::Missing_Coverage_Is_Refused: Missing_Coverage_Is_Refused
//!
//! ## Contract
//!
//! - Leaf `Inputs::Missing_Coverage_Is_Refused` of `Flow::Test::RouteState`;
//!   the parent router contract applies.

/// Proves missing `Coverage.json` is refused.
#[test]
fn Fn() {

	let Temp = tempfile::tempdir().expect("tempdir");

	let Error = RouteState::Fn::Fn(Temp.path()).expect_err("must refuse");

	assert!(Error.contains("Coverage_Unreadable"), "{Error}");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
