//! # Flow::Test::RouteState::Switch::Promote_Allows_Valid_Chain: Promote_Allows_Valid_Chain
//!
//! ## Contract
//!
//! - Leaf `Switch::Promote_Allows_Valid_Chain` of `Flow::Test::RouteState`; the
//!   parent router contract applies.

/// Proves valid chain promotions are accepted.
#[test]
fn Fn() {

	assert_eq!(
		RouteState::Switch::Promote::Fn(
			State::DriverCandidate,

			State::Observed,

			false,

			false
		),

		Ok(State::Observed)
	);

	assert_eq!(
		RouteState::Switch::Promote::Fn(
			State::DriverCandidate,

			State::Classified,

			false,

			false
		),

		Ok(State::Classified)
	);

	assert_eq!(
		RouteState::Switch::Promote::Fn(
			State::Observed,

			State::Classified,

			false,

			false
		),

		Ok(State::Classified)
	);

	assert_eq!(
		RouteState::Switch::Promote::Fn(
			State::Observed,

			State::Corroborated,

			true,

			false
		),

		Ok(State::Corroborated)
	);

	assert_eq!(
		RouteState::Switch::Promote::Fn(
			State::Observed,

			State::ProductTile,

			true,

			true
		),

		Ok(State::ProductTile)
	);

	assert_eq!(
		RouteState::Switch::Promote::Fn(
			State::Corroborated,

			State::ProductTile,

			true,

			true
		),

		Ok(State::ProductTile)
	);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
