//! # Flow::Test::RouteState::RouteSection::Real_Target_Keeps_Surface_ProductTile_402_And_Route_Counts: Real_Target_Keeps_Surface_ProductTile_402_And_Route_Counts
//!
//! ## Contract
//!
//! - Leaf `RouteSection::Real_Target_Keeps_Surface_ProductTile_402_And_Route_Counts` of `Flow::Test::RouteState`; the parent router contract applies.

/// Proves the real `Target/RouteState.json` keeps `402` surface
/// `ProductTile` rows and the full route counts when present.
#[test]
fn Fn() {

	let Target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Target");

	let Ledger = Target.join("RouteState.json");

	if !Ledger.is_file() {
		return;
	}

	let Value = JSON::Read::Fn(&Ledger).expect("read real ledger");

	assert_eq!(Value["counts"]["ProductTile"], json!(402));

	assert_eq!(
		Value["routeCounts"],

		json!({
			"Classified": 999,
			"DriverCandidate": 172,
			"ProductTile": 4,
			"total": crate::Support::Text::Route_Total::Fn(),
		})
	);

	assert_eq!(
		Value["routes"].as_array().expect("routes").len(),

		crate::Support::Text::Route_Total::Fn() as usize
	);

	RouteState::Check::Fn(&Target).expect("real ledger check");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
