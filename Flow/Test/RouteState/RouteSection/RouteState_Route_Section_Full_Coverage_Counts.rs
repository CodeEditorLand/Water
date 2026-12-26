//! # Flow::Test::RouteState::RouteSection::RouteState_Route_Section_Full_Coverage_Counts: RouteState_Route_Section_Full_Coverage_Counts
//!
//! ## Contract
//!
//! - Leaf `RouteSection::RouteState_Route_Section_Full_Coverage_Counts` of
//!   `Flow::Test::RouteState`; the parent router contract applies.

/// Proves the canonical `RouteRecord` fallback populates the full emitted route
/// section with `4` `ProductTile`, `172` `DriverCandidate` and `999`
/// `Classified` rows and that `Check` accepts it.
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Fixture::Fixture::Fn();

	let Value = RouteState::Fn::Fn(&Dir).expect("route state");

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
		Value["counts"]["routeTotal"],

		json!(crate::Support::Text::Route_Total::Fn())
	);

	assert_eq!(Value["counts"]["routeProductTile"], json!(4));

	assert_eq!(Value["counts"]["routeDriverCandidate"], json!(172));

	assert_eq!(Value["counts"]["routeClassified"], json!(999));

	assert_eq!(
		Value["inputs"]["Policy"]["routes"],

		json!(crate::Support::Text::Route_Total::Fn())
	);

	let Routes = Value["routes"].as_array().expect("routes");

	assert_eq!(Routes.len(), crate::Support::Text::Route_Total::Fn() as usize);

	let IDs:Vec<&str> =
		Routes.iter().filter_map(|Row| Row["ID"].as_str()).collect();

	assert!(
		IDs.windows(2).all(|Pair| Pair[0] < Pair[1]),

		"route rows must be sorted by unique ID"
	);

	assert_eq!(
		Routes
			.iter()
			.filter(|Row| Row["State"].as_str() == Some("ProductTile"))
			.count(),

		4
	);

	assert_eq!(
		Routes
			.iter()
			.filter(|Row| Row["State"].as_str() == Some("DriverCandidate"))
			.count(),

		172
	);

	assert_eq!(
		Routes
			.iter()
			.filter(|Row| Row["State"].as_str() == Some("Classified"))
			.count(),

		999
	);

	for ID in ["R1", "R2", "R3", "R42"] {
		assert_eq!(
			crate::Support::Text::Route_Entry::Fn(&Value, ID)["State"],

			json!("ProductTile")
		);
	}

	assert_eq!(
		crate::Support::Text::Route_Entry::Fn(&Value, "R4")["State"],

		json!("Classified")
	);

	assert_eq!(
		crate::Support::Text::Route_Entry::Fn(&Value, "R17")["State"],

		json!("Classified")
	);

	assert_eq!(
		Routes
			.iter()
			.filter(|Row| {
				Row["Kind"].as_str() == Some("Combination")

					&& Row["Status"].as_str() == Some("Valid")
			})
			.count(),

		crate::Support::Text::Route_Count::Fn("combinationsValid") as usize
	);

	assert_eq!(
		Routes
			.iter()
			.filter(|Row| {
				Row["Kind"].as_str() == Some("Combination")

					&& Row["Status"].as_str() == Some("Invalid")
			})
			.count(),

		crate::Support::Text::Route_Count::Fn("combinationsInvalid") as usize
	);

	for Row in Routes.iter().filter(|Row| {
		Row["Kind"].as_str() == Some("Combination")

			&& Row["Status"].as_str() == Some("Invalid")
	}) {
		assert!(
			Row["Reason"].as_str().unwrap_or("").starts_with("Invalid_Route: "),

			"invalid combination must carry invariant reason: {Row}"
		);
	}

	assert_eq!(
		Routes
			.iter()
			.filter(|Row| Row["Kind"].as_str() == Some("Profile"))
			.count(),

		crate::Support::Text::Route_Count::Fn("profiles") as usize
	);

	assert_eq!(
		Routes
			.iter()
			.filter(|Row| Row["Kind"].as_str() == Some("Overlay"))
			.count(),

		crate::Support::Text::Route_Count::Fn("overlays") as usize
	);

	let Detail = RouteState::Check::Fn(&Dir).expect("ledger check");

	assert!(Detail.contains("ProductTile 0"), "{Detail}");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
