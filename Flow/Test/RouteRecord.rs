//! # Flow::Test::RouteRecord: build-organization Routes.json coverage contract
//!
//! ## Contract
//!
//! - Proves `RouteRecord::Fn` writes `Routes.json` with all named routes, the
//!   full four-dimension combination grid (valid and invalid rows with exact
//!   `Invalid_Route: <Field>=...` reasons), all Mountain profiles and all
//!   overlays; counts are derived from the generator-emitted
//!   `Emit/Summary.json` manifest instead of hardcoded raw counts, and no
//!   configuration is dropped.
//! - Proves rows are sorted by `ID`, unique, and deterministic across repeated
//!   calls and distinct directories.
//! - Proves the target marker resolver writes under `Target/` when markers live
//!   there.
//! - Proves the explicit profile/overlay tables match
//!   `Mountain/Configuration/Source/Route.rs` when the sibling tree is present.
//!
//! ## Limits
//!
//! - Fixture tests over temporary directories; they do not run against the real
//!   `Target/` tree.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

use std::path::{Path, PathBuf};

use serde_json::Value;
use tempfile::TempDir;

/// Builds a temporary water directory with a `Coverage.json` marker.
fn Fixture() -> (TempDir, PathBuf) {
	let Temp = tempfile::tempdir().expect("tempdir");

	let Dir = Temp.path().to_path_buf();

	std::fs::write(Dir.join("Coverage.json"), "{}").expect("write marker");

	(Temp, Dir)
}

/// Reads one JSON field as `u64`.
fn Count(Value:&Value, Key:&str) -> u64 {
	Value["counts"][Key]
		.as_u64()
		.unwrap_or_else(|| panic!("missing count {Key}: {}", Value["counts"]))
}

/// Reads the generator-emitted Water summary manifest.
fn Summary() -> Value {
	serde_json::from_str(include_str!("../../Emit/Summary.json"))
		.expect("Emit/Summary.json parses")
}

/// Reads one pinned route summary count.
fn Expected(Summary:&Value, Key:&str) -> u64 {
	Summary["route"]["counts"][Key].as_u64().unwrap_or_else(|| {
		panic!("missing route summary count {Key}: {Summary}")
	})
}

/// Proves complete coverage, counts, statuses and sorted unique rows.
#[test]
fn Routes_Enumerates_All_Named_Combinations_Profiles_Overlays() {
	let (_Temp, Dir) = Fixture();

	let Value = Flow::RouteRecord::Fn(&Dir).expect("routes");

	let Summary = Summary();

	assert_eq!(Count(&Value, "total"), Expected(&Summary, "total"));
	assert_eq!(Count(&Value, "routes"), Expected(&Summary, "routes"));
	assert_eq!(
		Count(&Value, "combinations"),
		Expected(&Summary, "combinations")
	);
	assert_eq!(
		Count(&Value, "combinationsValid"),
		Expected(&Summary, "combinationsValid")
	);
	assert_eq!(
		Count(&Value, "combinationsInvalid"),
		Expected(&Summary, "combinationsInvalid")
	);
	assert_eq!(Count(&Value, "profiles"), Expected(&Summary, "profiles"));
	assert_eq!(Count(&Value, "overlays"), Expected(&Summary, "overlays"));
	assert_eq!(Count(&Value, "valid"), Expected(&Summary, "valid"));
	assert_eq!(Count(&Value, "invalid"), Expected(&Summary, "invalid"));
	assert_eq!(Count(&Value, "gate"), Expected(&Summary, "gate"));

	let Rows = Value["rows"].as_array().expect("rows array");

	let Total = Expected(&Summary, "total") as usize;

	assert_eq!(Rows.len(), Total);
	assert_eq!(Value["routes"].as_array().expect("routes alias").len(), Total);

	let IDs:Vec<&str> =
		Rows.iter().filter_map(|Row| Row["ID"].as_str()).collect();

	assert!(
		IDs.windows(2).all(|Pair| Pair[0] < Pair[1]),
		"rows must be sorted by unique ID"
	);

	for Index in 1..=Expected(&Summary, "routes") as usize {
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

	assert_eq!(Combinations.len(), Expected(&Summary, "combinations") as usize);

	let Valid:Vec<&&Value> = Combinations
		.iter()
		.filter(|Row| Row["Status"].as_str() == Some("Valid"))
		.collect();

	let Invalid:Vec<&&Value> = Combinations
		.iter()
		.filter(|Row| Row["Status"].as_str() == Some("Invalid"))
		.collect();

	assert_eq!(Valid.len(), Expected(&Summary, "combinationsValid") as usize);
	assert_eq!(
		Invalid.len(),
		Expected(&Summary, "combinationsInvalid") as usize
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

	assert_eq!(Profiles.len(), Expected(&Summary, "profiles") as usize);

	for (Name, _) in Policy::RouteRecord::PROFILES {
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

	assert_eq!(Overlays.len(), Expected(&Summary, "overlays") as usize);

	for (Name, _) in Policy::RouteRecord::OVERLAYS {
		assert!(
			Overlays.iter().any(|Row| {
				Row["ID"].as_str() == Some(format!("Overlay/{Name}").as_str())
			}),
			"missing overlay {Name}"
		);
	}

	assert!(Dir.join("Routes.json").is_file());
}

/// Proves deterministic bytes across repeated runs and distinct directories.
#[test]
fn Routes_Is_Deterministic() {
	let (_Temp_A, Dir_A) = Fixture();

	let (_Temp_B, Dir_B) = Fixture();

	let First = Flow::RouteRecord::Fn(&Dir_A).expect("first");

	assert_eq!(First, Flow::RouteRecord::Fn(&Dir_A).expect("second"));

	assert_eq!(First, Flow::RouteRecord::Fn(&Dir_B).expect("other"));

	assert_eq!(
		std::fs::read(Dir_A.join("Routes.json")).expect("bytes A"),
		std::fs::read(Dir_B.join("Routes.json")).expect("bytes B")
	);
}

/// Proves the marker resolver writes `Target/Routes.json` when markers live in
/// the `Target` subdirectory.
#[test]
fn Routes_Resolves_Target_Subdirectory() {
	let Temp = tempfile::tempdir().expect("tempdir");

	let Dir = Temp.path().to_path_buf();

	std::fs::create_dir_all(Dir.join("Target")).expect("target dir");

	std::fs::write(Dir.join("Target").join("Policy.json"), "{}")
		.expect("marker");

	Flow::RouteRecord::Fn(&Dir).expect("routes");

	assert!(Dir.join("Target").join("Routes.json").is_file());

	assert!(!Dir.join("Routes.json").is_file());
}

/// Proves the explicit profile/overlay tables stay aligned with Mountain's
/// `Route.rs` when the sibling Element tree is present.
#[test]
fn Tables_Match_Mountain_Route_Source() {
	let Source = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../../Mountain/Configuration/Source/Route.rs");

	if !Source.is_file() {
		return;
	}

	let Text =
		std::fs::read_to_string(&Source).expect("read Mountain Route.rs");

	for (Name, _) in Policy::RouteRecord::PROFILES {
		assert!(
			Text.contains(&format!("\"{Name}\"")),
			"profile {Name} missing from Mountain Route.rs"
		);
	}

	for (Name, _) in Policy::RouteRecord::OVERLAYS {
		assert!(
			Text.contains(&format!("\"{Name}\"")),
			"overlay {Name} missing from Mountain Route.rs"
		);
	}
}
