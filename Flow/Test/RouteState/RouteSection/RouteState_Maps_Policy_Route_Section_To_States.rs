//! # Flow::Test::RouteState::RouteSection::RouteState_Maps_Policy_Route_Section_To_States: RouteState_Maps_Policy_Route_Section_To_States
//!
//! ## Contract
//!
//! - Leaf `RouteSection::RouteState_Maps_Policy_Route_Section_To_States` of
//!   `Flow::Test::RouteState`; the parent router contract applies.

/// Proves explicit `Policy.json` `routes` rows map to the route section with
/// sorted IDs, `routeCounts`, `inputs.Policy.routes` and per-state rows.
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Fixture::Fixture::Fn();

	let Policy_Path = Dir.join("Policy.json");

	let mut Policy = JSON::Read::Fn(&Policy_Path).expect("policy");

	let Wanted = [
		"R2",

		"R4",

		"R17",

		"Combination/Tauri/Static/CocoonNode/TauriIPC",

		"Combination/Electron/Static/CocoonNode/TauriIPC",

		"Profile/debug",

		"Overlay/Bundled",
	];

	let Rows:Vec<Value> = Policy::RouteRecord::Policy_Rows::Fn()
		.into_iter()
		.filter(|Row| Wanted.contains(&Row.ID.as_str()))
		.map(|Row| serde_json::to_value(Row).expect("policy row"))
		.collect();

	assert_eq!(Rows.len(), Wanted.len());

	Policy["routes"] = json!(Rows);

	JSON::Write::Fn(&Policy_Path, &Policy).expect("write policy");

	let Value = RouteState::Fn::Fn(&Dir).expect("route state");

	assert_eq!(Value["inputs"]["Policy"]["routes"], json!(7));

	assert_eq!(
		Value["routeCounts"],

		json!({
			"Classified": 3,
			"DriverCandidate": 3,
			"ProductTile": 1,
			"total": 7,
		})
	);

	assert_eq!(Value["counts"]["routeTotal"], json!(7));

	assert_eq!(Value["counts"]["routeProductTile"], json!(1));

	assert_eq!(Value["counts"]["routeDriverCandidate"], json!(3));

	assert_eq!(Value["counts"]["routeClassified"], json!(3));

	let Routes = Value["routes"].as_array().expect("routes");

	assert_eq!(Routes.len(), 7);

	let IDs:Vec<&str> =
		Routes.iter().filter_map(|Row| Row["ID"].as_str()).collect();

	assert!(
		IDs.windows(2).all(|Pair| Pair[0] < Pair[1]),

		"route rows must be sorted by unique ID: {IDs:?}"
	);

	let Valid_Route = crate::Support::Text::Route_Entry::Fn(&Value, "R2");

	assert_eq!(Valid_Route["State"], json!("ProductTile"));

	assert_eq!(Valid_Route["Classification"], json!("ValidRoute"));

	assert_eq!(Valid_Route["Status"], json!("Valid"));

	assert_eq!(Valid_Route["Strategy"], json!("Fuzz"));

	let Gate_Route = crate::Support::Text::Route_Entry::Fn(&Value, "R4");

	assert_eq!(Gate_Route["State"], json!("Classified"));

	assert_eq!(Gate_Route["Classification"], json!("Gate"));

	assert_eq!(Gate_Route["Strategy"], json!("Skip"));

	let Invalid_Route = crate::Support::Text::Route_Entry::Fn(&Value, "R17");

	assert_eq!(Invalid_Route["State"], json!("Classified"));

	assert_eq!(Invalid_Route["Classification"], json!("Invalid"));

	assert!(
		Invalid_Route["Reason"]
			.as_str()
			.unwrap_or("")
			.starts_with("Invalid_Route: "),

		"{Invalid_Route}"
	);

	let Valid_Combination = crate::Support::Text::Route_Entry::Fn(
		&Value,

		"Combination/Tauri/Static/CocoonNode/TauriIPC",
	);

	assert_eq!(Valid_Combination["State"], json!("DriverCandidate"));

	assert_eq!(Valid_Combination["Classification"], json!("ValidVariant"));

	let Invalid_Combination = crate::Support::Text::Route_Entry::Fn(
		&Value,

		"Combination/Electron/Static/CocoonNode/TauriIPC",
	);

	assert_eq!(Invalid_Combination["State"], json!("Classified"));

	assert_eq!(Invalid_Combination["Classification"], json!("Invalid"));

	assert_eq!(
		crate::Support::Text::Route_Entry::Fn(&Value, "Profile/debug")["State"],

		json!("DriverCandidate")
	);

	assert_eq!(
		crate::Support::Text::Route_Entry::Fn(&Value, "Overlay/Bundled")["State"],

		json!("DriverCandidate")
	);

	RouteState::Check::Fn(&Dir).expect("ledger check");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
