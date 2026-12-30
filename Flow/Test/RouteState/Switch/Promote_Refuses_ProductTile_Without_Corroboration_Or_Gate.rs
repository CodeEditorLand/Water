//! # Flow::Test::RouteState::Switch::Promote_Refuses_ProductTile_Without_Corroboration_Or_Gate: Promote_Refuses_ProductTile_Without_Corroboration_Or_Gate
//!
//! ## Contract
//!
//! - Leaf `Switch::Promote_Refuses_ProductTile_Without_Corroboration_Or_Gate`
//!   of `Flow::Test::RouteState`; the parent router contract applies.

/// Proves `ProductTile` requires both corroboration and gate.
#[test]
fn Fn() {

	let Missing_Both = RouteState::Switch::Promote::Fn(
		State::Observed,

		State::ProductTile,

		false,

		false,
	)
	.expect_err("must refuse missing both");

	assert!(
		Missing_Both.contains("ProductTile_Requires_Corroboration_And_Gate"),

		"{Missing_Both}"
	);

	let Missing_Corroboration = RouteState::Switch::Promote::Fn(
		State::Observed,

		State::ProductTile,

		false,

		true,
	)
	.expect_err("must refuse missing corroboration");

	assert!(
		Missing_Corroboration.contains("ProductTile_Requires_Corroboration"),

		"{Missing_Corroboration}"
	);

	let Missing_Gate = RouteState::Switch::Promote::Fn(
		State::Observed,

		State::ProductTile,

		true,

		false,
	)
	.expect_err("must refuse missing gate");

	assert!(
		Missing_Gate.contains("ProductTile_Requires_Gate"),

		"{Missing_Gate}"
	);

	let Classified = RouteState::Switch::Promote::Fn(
		State::Classified,

		State::ProductTile,

		true,

		true,
	)
	.expect_err("classified rows are not product");

	assert!(Classified.contains("ProductTile_From_Classified"), "{Classified}");

	let Corroborated_Jump = RouteState::Switch::Promote::Fn(
		State::DriverCandidate,

		State::Corroborated,

		true,

		true,
	)
	.expect_err("must refuse unobserved corroboration");

	assert!(
		Corroborated_Jump.contains("Corroborated_From_DriverCandidate"),

		"{Corroborated_Jump}"
	);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
