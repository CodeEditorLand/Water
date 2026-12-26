//! # Flow::Test::RouteState::Inputs::Malformed_Unobservable_Is_Refused: Malformed_Unobservable_Is_Refused
//!
//! ## Contract
//!
//! - Leaf `Inputs::Malformed_Unobservable_Is_Refused` of
//!   `Flow::Test::RouteState`; the parent router contract applies.

/// Proves malformed `Unobservable.json` rows are refused.
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Fixture::Fixture::Fn();

	crate::Support::Fixture::Write::Fn(
		&Dir,

		"Unobservable.json",

		&json!([
			{
				"Surface": "ExtHostRPC/unobservable",
			},
		]),
	);

	let Error = RouteState::Fn::Fn(&Dir).expect_err("must refuse");

	assert!(Error.contains("missing non-empty string `Witness`"), "{Error}");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
