//! # Flow::Test::RouteState::Check::Check_Refuses_Invalid_Route_Section: Check_Refuses_Invalid_Route_Section
//!
//! ## Contract
//!
//! - Leaf `Check::Check_Refuses_Invalid_Route_Section` of
//!   `Flow::Test::RouteState`; the parent router contract applies.

/// Proves `Check` refuses malformed, unsorted, duplicate, invalid-state and
/// miscounted route sections.
#[test]
fn Fn() {

	let Cases:Vec<(&str, Box<dyn Fn(&mut Value)>)> = vec![
		(
			"Route_Unknown_State",

			Box::new(|Value| {
				Value["routes"][0]["State"] = json!("Bogus");
			}),
		),

		(
			"Route_Unknown_Status",

			Box::new(|Value| {
				Value["routes"][0]["Status"] = json!("Maybe");
			}),
		),

		(
			"Routes_Unsorted",

			Box::new(|Value| {
				let Routes = Value["routes"].as_array_mut().expect("routes");

				Routes.swap(0, 1);
			}),
		),

		(
			"Duplicate_Route_ID",

			Box::new(|Value| {
				let Routes = Value["routes"].as_array_mut().expect("routes");

				let First = Routes[0].clone();

				Routes[1] = First;
			}),
		),

		(
			"Route_Classified_Missing_Reason",

			Box::new(|Value| {
				let Row = Value["routes"]
					.as_array_mut()
					.expect("routes")
					.iter_mut()
					.find(|Row| Row["State"].as_str() == Some("Classified"))
					.expect("classified row");

				Row["Reason"] = json!("");
			}),
		),

		(
			"Route_ProductTile_Invalid",

			Box::new(|Value| {
				let Row = Value["routes"]
					.as_array_mut()
					.expect("routes")
					.iter_mut()
					.find(|Row| Row["State"].as_str() == Some("ProductTile"))
					.expect("product row");

				Row["Status"] = json!("Gate");
			}),
		),

		(
			"Count_Mismatch: routeProductTile",

			Box::new(|Value| {
				Value["counts"]["routeProductTile"] = json!(5);
			}),
		),
	];

	for (Expected, Mutate) in Cases {
		let (_Temp, Dir) = crate::Support::Fixture::Fixture::Fn();

		RouteState::Fn::Fn(&Dir).expect("ledger");

		let Path = Dir.join("RouteState.json");

		let mut Value = JSON::Read::Fn(&Path).expect("read ledger");

		Mutate(&mut Value);

		JSON::Write::Fn(&Path, &Value).expect("write ledger");

		let Error = RouteState::Check::Fn(&Dir).expect_err("must refuse");

		assert!(Error.contains(Expected), "expected {Expected} in {Error}");
	}
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
