//! # Flow::Test::RouteState::Switch::Promote_Refuses_DriverCandidate_To_ProductTile: Promote_Refuses_DriverCandidate_To_ProductTile
//!
//! ## Contract
//!
//! - Leaf `Switch::Promote_Refuses_DriverCandidate_To_ProductTile` of
//!   `Flow::Test::RouteState`; the parent router contract applies.

/// Proves `DriverCandidate -> ProductTile` is refused even with evidence.
#[test]
fn Fn() {

	let Error = RouteState::Switch::Promote::Fn(
		State::DriverCandidate,

		State::ProductTile,

		true,

		true,
	)
	.expect_err("must refuse jump");

	assert!(Error.contains("DriverCandidate_To_ProductTile"), "{Error}");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
