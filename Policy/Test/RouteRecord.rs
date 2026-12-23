//! # Policy::Test::RouteRecord: route/variant coverage in Policy.json
//!
//! ## Contract
//!
//! - Proves `RouteRecord::Rows` enumerates all named routes, all four-dimension
//!   combinations (valid and invalid), all profiles and all overlays, sorted by
//!   `ID`; counts are derived from the generator-emitted `Emit/Summary.json`
//!   manifest instead of hardcoded raw counts.
//! - Proves `RouteRecord::Policy_Rows` gives every row a non-empty `Strategy`,
//!   `Reason`, `Witness`, `Evidence` and a 64-hex `Digest`.
//! - Proves `Policy::Policy::Fn` writes the `routes` array into `Policy.json`
//!   while keeping the surface total at `550`.
//!
//! ## Limits
//!
//! - One fixture run against the pinned VS Code Editor; deterministic rows are
//!   pure data and do not read the Editor.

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

use std::path::PathBuf;

use serde_json::Value;

/// Pinned VS Code Editor path used by the Policy suite.
fn Editor() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../..")
		.join("Dependency/Microsoft/Dependency/Editor")
}

/// Writes the seven route-declared Node builtins into `<Out>/Dictionary.json`.
fn Write_Dictionary(Out:&std::path::Path) {
	std::fs::write(
		Out.join("Dictionary.json"),
		serde_json::json!({ "surfaces": [
		"Node/fs",
		"Node/os",
		"Node/crypto",
		"Node/child_process",
		"Node/net",
		"Node/http",
		"Node/worker_threads",
	] })
		.to_string(),
	)
	.expect("write Dictionary.json");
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

/// Proves pure route/variant coverage and Policy row fields.
#[test]
fn RouteRecord_Covers_All_Configurations() {
	let Rows = Policy::RouteRecord::Rows();

	let Summary = Summary();

	let Total = Expected(&Summary, "total") as usize;

	assert_eq!(Rows.len(), Total);

	assert!(
		Rows.windows(2).all(|Pair| Pair[0].ID < Pair[1].ID),
		"route rows must be sorted by unique ID"
	);

	assert_eq!(
		Rows.iter().filter(|Row| Row.Kind == "Route").count(),
		Expected(&Summary, "routes") as usize
	);

	assert_eq!(
		Rows.iter().filter(|Row| Row.Kind == "Combination").count(),
		Expected(&Summary, "combinations") as usize
	);

	assert_eq!(
		Rows.iter()
			.filter(|Row| Row.Kind == "Combination" && Row.Status == "Valid")
			.count(),
		Expected(&Summary, "combinationsValid") as usize
	);

	assert_eq!(
		Rows.iter()
			.filter(|Row| Row.Kind == "Combination" && Row.Status == "Invalid")
			.count(),
		Expected(&Summary, "combinationsInvalid") as usize
	);

	assert_eq!(
		Rows.iter().filter(|Row| Row.Kind == "Profile").count(),
		Expected(&Summary, "profiles") as usize
	);

	assert_eq!(
		Rows.iter().filter(|Row| Row.Kind == "Overlay").count(),
		Expected(&Summary, "overlays") as usize
	);

	for Index in 1..=Expected(&Summary, "routes") as usize {
		let ID = format!("R{Index}");

		assert!(
			Rows.iter().any(|Row| Row.ID == ID && Row.Kind == "Route"),
			"missing named route {ID}"
		);
	}

	// Non-debug-mountain variant routes stay in the model with their expected
	// status: R2 is Valid; the other eight are Gate until wired.
	for (ID, Expected) in [
		("R2", "Valid"),
		("R4", "Gate"),
		("R5", "Gate"),
		("R7", "Gate"),
		("R10", "Gate"),
		("R12", "Gate"),
		("R30", "Gate"),
		("R31", "Gate"),
		("R33", "Gate"),
	] {
		assert_eq!(
			Rows.iter()
				.find(|Row| Row.ID == ID && Row.Kind == "Route")
				.unwrap_or_else(|| panic!("missing variant route {ID}"))
				.Status,
			Expected,
			"variant route {ID} status"
		);
	}

	for Profile in [
		"Profile/production-server",
		"Profile/debug-server",
		"Profile/production-ipc",
		"Profile/debug-ipc",
		"Profile/production-embedded",
		"Profile/debug-embedded",
		"Profile/production-minimal",
		"Profile/debug-minimal",
		"Profile/production-headless",
		"Profile/debug-headless",
		"Profile/production-worker",
		"Profile/debug-worker",
		"Profile/production-remote",
		"Profile/debug-remote",
		"Profile/debug-electron",
	] {
		assert!(
			Rows.iter().any(|Row| Row.Kind == "Profile" && Row.ID == Profile),
			"missing variant profile {Profile}"
		);
	}

	for Row in Rows.iter().filter(|Row| Row.Status == "Invalid") {
		assert!(
			Row.Reason.starts_with("Invalid_Route: "),
			"invalid route must carry exact invariant reason: {}",
			Row.Reason
		);
	}

	let Policy_Rows = Policy::RouteRecord::Policy_Rows();

	assert_eq!(Policy_Rows.len(), Total);

	for Row in Policy_Rows {
		assert!(!Row.Strategy.is_empty(), "missing strategy for {}", Row.ID);

		assert!(!Row.Reason.is_empty(), "missing reason for {}", Row.ID);

		assert!(!Row.Witness.is_empty(), "missing witness for {}", Row.ID);

		assert!(!Row.Evidence.is_empty(), "missing evidence for {}", Row.ID);

		assert_eq!(Row.Digest.len(), 64, "digest length for {}", Row.ID);

		assert!(
			Row.Digest.chars().all(|Each| Each.is_ascii_hexdigit()),
			"digest hex for {}",
			Row.ID
		);
	}
}

/// Proves `Policy::Policy::Fn` writes the `routes` array without changing the
/// surface partition.
#[test]
fn Policy_Output_Includes_Routes() {
	let Out = tempfile::tempdir().expect("temp out");

	Write_Dictionary(Out.path());

	let Value = Policy::Policy::Fn(&Editor(), Out.path()).expect("policy");

	assert_eq!(
		Value["surfaces"].as_array().expect("surfaces").len(),
		550,
		"surface count must stay 550"
	);

	let Routes = Value["routes"].as_array().expect("routes array");

	assert_eq!(Routes.len(), Expected(&Summary(), "total") as usize);

	let IDs:Vec<&str> =
		Routes.iter().filter_map(|Row| Row["ID"].as_str()).collect();

	assert!(IDs.windows(2).all(|Pair| Pair[0] < Pair[1]));

	for Row in Routes {
		for Key in ["ID", "Kind", "Status", "Strategy", "Reason", "Digest"] {
			assert!(
				Row[Key].as_str().map(|Text| !Text.is_empty()).unwrap_or(false),
				"route row missing {Key}: {Row}"
			);
		}

		assert!(
			Row["Witness"]
				.as_array()
				.map(|Items| !Items.is_empty())
				.unwrap_or(false),
			"route row missing Witness: {Row}"
		);
	}
}
