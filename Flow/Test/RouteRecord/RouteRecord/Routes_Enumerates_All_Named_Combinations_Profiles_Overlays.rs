//! # Flow::Test::RouteRecord::RouteRecord::Routes_Enumerates_All_Named_Combinations_Profiles_Overlays: Routes_Enumerates_All_Named_Combinations_Profiles_Overlays
//!
//! ## Contract
//!
//! - Leaf `RouteRecord::Routes_Enumerates_All_Named_Combinations_Profiles_Overlays` of `Flow::Test::RouteRecord`; the parent router contract applies.

/// Proves complete coverage, counts, statuses and sorted unique rows.
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Fixture::Fn();

	Policy::RouteRecord::Check::Fn().expect("route spec check passes");

	let Value = Flow::RouteRecord::Fn(&Dir).expect("routes");

	let Summary = crate::Support::Summary::Fn();

	assert_eq!(
		crate::Support::Count::Fn(&Value, "total"),

		crate::Support::Expected::Fn(&Summary, "total")
	);

	assert_eq!(
		crate::Support::Count::Fn(&Value, "routes"),

		crate::Support::Expected::Fn(&Summary, "routes")
	);

	assert_eq!(
		crate::Support::Count::Fn(&Value, "combinations"),

		crate::Support::Expected::Fn(&Summary, "combinations")
	);

	assert_eq!(
		crate::Support::Count::Fn(&Value, "combinationsValid"),

		crate::Support::Expected::Fn(&Summary, "combinationsValid")
	);

	assert_eq!(
		crate::Support::Count::Fn(&Value, "combinationsInvalid"),

		crate::Support::Expected::Fn(&Summary, "combinationsInvalid")
	);

	assert_eq!(
		crate::Support::Count::Fn(&Value, "profiles"),

		crate::Support::Expected::Fn(&Summary, "profiles")
	);

	assert_eq!(
		crate::Support::Count::Fn(&Value, "overlays"),

		crate::Support::Expected::Fn(&Summary, "overlays")
	);

	assert_eq!(
		crate::Support::Count::Fn(&Value, "valid"),

		crate::Support::Expected::Fn(&Summary, "valid")
	);

	assert_eq!(
		crate::Support::Count::Fn(&Value, "invalid"),

		crate::Support::Expected::Fn(&Summary, "invalid")
	);

	assert_eq!(
		crate::Support::Count::Fn(&Value, "gate"),

		crate::Support::Expected::Fn(&Summary, "gate")
	);

	let Rows = Value["rows"].as_array().expect("rows array");

	let Total = crate::Support::Expected::Fn(&Summary, "total") as usize;

	assert_eq!(Rows.len(), Total);

	assert_eq!(Value["routes"].as_array().expect("routes alias").len(), Total);

	let IDs:Vec<&str> =
		Rows.iter().filter_map(|Row| Row["ID"].as_str()).collect();

	assert!(
		IDs.windows(2).all(|Pair| Pair[0] < Pair[1]),

		"rows must be sorted by unique ID"
	);

	for Index in 1..=crate::Support::Expected::Fn(&Summary, "routes") as usize {
		let ID = format!("R{Index}");

		let Row = Rows
			.iter()
			.find(|Row| Row["ID"].as_str() == Some(ID.as_str()))
			.unwrap_or_else(|| panic!("missing named route {ID}"));

		assert_eq!(Row["Kind"].as_str(), Some("Route"));

		assert_eq!(Row["Route"].as_str(), Some(ID.as_str()));

		assert!(matches!(
			Row["Status"].as_str(),

			Some("Valid" | "Invalid" | "Gate")
		));

		assert!(!Row["Reason"].as_str().unwrap_or("").is_empty());

		assert!(!Row["Evidence"].as_str().unwrap_or("").is_empty());
	}

	let Combinations:Vec<&Value> = Rows
		.iter()
		.filter(|Row| Row["Kind"].as_str() == Some("Combination"))
		.collect();

	assert_eq!(
		Combinations.len(),

		crate::Support::Expected::Fn(&Summary, "combinations") as usize
	);

	let Valid:Vec<&&Value> = Combinations
		.iter()
		.filter(|Row| Row["Status"].as_str() == Some("Valid"))
		.collect();

	let Invalid:Vec<&&Value> = Combinations
		.iter()
		.filter(|Row| Row["Status"].as_str() == Some("Invalid"))
		.collect();

	assert_eq!(
		Valid.len(),

		crate::Support::Expected::Fn(&Summary, "combinationsValid") as usize
	);

	assert_eq!(
		Invalid.len(),

		crate::Support::Expected::Fn(&Summary, "combinationsInvalid") as usize
	);

	for Row in Invalid {
		let Reason = Row["Reason"].as_str().expect("invalid reason");

		assert!(
			Reason.starts_with("Invalid_Route: "),

			"invalid combination must name the invariant: {Reason}"
		);
	}

	let Profiles:Vec<&Value> = Rows
		.iter()
		.filter(|Row| Row["Kind"].as_str() == Some("Profile"))
		.collect();

	assert_eq!(
		Profiles.len(),

		crate::Support::Expected::Fn(&Summary, "profiles") as usize
	);

	for (Name, _) in Policy::RouteRecord::Constants::Profiles::Const {
		assert!(
			Profiles.iter().any(|Row| {
				Row["ID"].as_str() == Some(format!("Profile/{Name}").as_str())
			}),

			"missing profile {Name}"
		);
	}

	let Overlays:Vec<&Value> = Rows
		.iter()
		.filter(|Row| Row["Kind"].as_str() == Some("Overlay"))
		.collect();

	assert_eq!(
		Overlays.len(),

		crate::Support::Expected::Fn(&Summary, "overlays") as usize
	);

	for (Name, _) in Policy::RouteRecord::Constants::Overlays::Const {
		assert!(
			Overlays.iter().any(|Row| {
				Row["ID"].as_str() == Some(format!("Overlay/{Name}").as_str())
			}),

			"missing overlay {Name}"
		);
	}

	assert!(Dir.join("Routes.json").is_file());
}

use std::path::{Path, PathBuf};

use serde_json::Value;

use tempfile::TempDir;
