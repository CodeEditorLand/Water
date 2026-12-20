//! # Flow::Test::RouteRecord: build-organization Routes.json coverage contract
//!
//! ## Contract
//!
//! - Proves `RouteRecord::Fn` writes `Routes.json` with all `R1`-`R43` named
//!   routes, the full `840` four-dimension combination grid (`84` valid, `756`
//!   invalid with exact `Invalid_Route: <Field>=...` reasons), all `35`
//!   Mountain profiles and all `13` overlays; no configuration is dropped.
//! - Proves rows are sorted by `ID`, unique, and deterministic across repeated
//!   calls and distinct directories.
//! - Proves the target marker resolver writes under `Target/` when markers
//!   live there.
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

/// Proves complete coverage, counts, statuses and sorted unique rows.
#[test]
fn Routes_Enumerates_All_Named_Combinations_Profiles_Overlays() {
	let (_Temp, Dir) = Fixture();

	let Value = Flow::RouteRecord::Fn(&Dir).expect("routes");

	assert_eq!(Count(&Value, "total"), 931);
	assert_eq!(Count(&Value, "routes"), 43);
	assert_eq!(Count(&Value, "combinations"), 840);
	assert_eq!(Count(&Value, "combinationsValid"), 84);
	assert_eq!(Count(&Value, "combinationsInvalid"), 756);
	assert_eq!(Count(&Value, "profiles"), 35);
	assert_eq!(Count(&Value, "overlays"), 13);
	assert_eq!(Count(&Value, "valid"), 136);
	assert_eq!(Count(&Value, "invalid"), 757);
	assert_eq!(Count(&Value, "gate"), 38);

	let Rows = Value["rows"].as_array().expect("rows array");

	assert_eq!(Rows.len(), 931);
	assert_eq!(
		Value["routes"].as_array().expect("routes alias").len(),
		931
	);

	let IDs:Vec<&str> =
		Rows.iter().filter_map(|Row| Row["ID"].as_str()).collect();

	assert!(
		IDs.windows(2).all(|Pair| Pair[0] < Pair[1]),
		"rows must be sorted by unique ID"
	);

	for Index in 1..=43 {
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

	assert_eq!(Combinations.len(), 840);

	let Valid:Vec<&&Value> = Combinations
		.iter()
		.filter(|Row| Row["Status"].as_str() == Some("Valid"))
		.collect();

	let Invalid:Vec<&&Value> = Combinations
		.iter()
		.filter(|Row| Row["Status"].as_str() == Some("Invalid"))
		.collect();

	assert_eq!(Valid.len(), 84);
	assert_eq!(Invalid.len(), 756);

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

	assert_eq!(Profiles.len(), 35);

	for (Name, _) in Policy::RouteRecord::PROFILES {
		let ID = format!("Profile/{Name}");

		assert!(
			Profiles.iter().any(|Row| Row["ID"].as_str() == Some(ID.as_str())),
			"missing profile {Name}"
		);
	}

	let Overlays:Vec<&Value> = Rows
		.iter()
		.filter(|Row| Row["Kind"].as_str() == Some("Overlay"))
		.collect();

	assert_eq!(Overlays.len(), 13);

	for (Name, _) in Policy::RouteRecord::OVERLAYS {
		let ID = format!("Overlay/{Name}");

		assert!(
			Overlays.iter().any(|Row| Row["ID"].as_str() == Some(ID.as_str())),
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

	let Second = Flow::RouteRecord::Fn(&Dir_A).expect("second");

	assert_eq!(First, Second);

	let Other = Flow::RouteRecord::Fn(&Dir_B).expect("other");

	assert_eq!(First, Other);

	let Bytes_A = std::fs::read(Dir_A.join("Routes.json")).expect("bytes A");

	let Bytes_B = std::fs::read(Dir_B.join("Routes.json")).expect("bytes B");

	assert_eq!(Bytes_A, Bytes_B);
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

	let Text = std::fs::read_to_string(&Source).expect("read Mountain Route.rs");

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
