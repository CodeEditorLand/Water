//! # Flow::Test::RouteState::Switch::Demote_Returns_Rows_To_Gap_And_Refuses_Gap: Demote_Returns_Rows_To_Gap_And_Refuses_Gap
//!
//! ## Contract
//!
//! - Leaf `Switch::Demote_Returns_Rows_To_Gap_And_Refuses_Gap` of
//!   `Flow::Test::RouteState`; the parent router contract applies.

/// Proves `RouteState::Switch::Demote::Fn` returns rows to `Gap` and refuses
/// `Gap`.
#[test]
fn Fn() {

	assert_eq!(
		RouteState::Switch::Demote::Fn(State::ProductTile),

		Ok(State::Gap)
	);

	assert_eq!(RouteState::Switch::Demote::Fn(State::Observed), Ok(State::Gap));

	assert_eq!(
		RouteState::Switch::Demote::Fn(State::Classified),

		Ok(State::Gap)
	);

	let Error = RouteState::Switch::Demote::Fn(State::Gap)
		.expect_err("gap cannot demote");

	assert!(Error.contains("Already_Gap"), "{Error}");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
