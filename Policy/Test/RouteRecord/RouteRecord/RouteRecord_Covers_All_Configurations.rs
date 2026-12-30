//! # Policy::Test::RouteRecord::RouteRecord::RouteRecord_Covers_All_Configurations: RouteRecord_Covers_All_Configurations
//!
//! ## Contract
//!
//! - Leaf `RouteRecord::RouteRecord_Covers_All_Configurations` of
//!   `Policy::Test::RouteRecord`; the parent router contract applies.

/// Proves pure route/variant coverage and Policy row fields.
#[test]
fn Fn() {

	let Rows = Policy::RouteRecord::Rows::Fn();

	Policy::RouteRecord::Check::Fn().expect("route spec check passes");

	// Canonical route counts stay pinned as typed constants in the typed
	// `Policy::RouteRecord::Rows` owner's test.
	for (Key, Expected) in [
		("total", 1175u64),

		("routes", 43),

		("combinations", 1080),

		("combinationsValid", 120),

		("combinationsInvalid", 960),

		("profiles", 39),

		("overlays", 13),

		("valid", 176),

		("invalid", 961),

		("gate", 38),
	] {
		assert_eq!(
			crate::Support::Expected::Fn(Key),

			Expected,

			"route count {Key}"
		);
	}

	let Total = crate::Support::Expected::Fn("total") as usize;

	assert_eq!(Rows.len(), Total);

	assert!(
		Rows.windows(2).all(|Pair| Pair[0].ID < Pair[1].ID),

		"route rows must be sorted by unique ID"
	);

	assert_eq!(
		Rows.iter().filter(|Row| Row.Kind == "Route").count(),

		crate::Support::Expected::Fn("routes") as usize
	);

	assert_eq!(
		Rows.iter().filter(|Row| Row.Kind == "Combination").count(),

		crate::Support::Expected::Fn("combinations") as usize
	);

	assert_eq!(
		Rows.iter()
			.filter(|Row| Row.Kind == "Combination" && Row.Status == "Valid")
			.count(),

		crate::Support::Expected::Fn("combinationsValid") as usize
	);

	assert_eq!(
		Rows.iter()
			.filter(|Row| Row.Kind == "Combination" && Row.Status == "Invalid")
			.count(),

		crate::Support::Expected::Fn("combinationsInvalid") as usize
	);

	assert_eq!(
		Rows.iter().filter(|Row| Row.Kind == "Profile").count(),

		crate::Support::Expected::Fn("profiles") as usize
	);

	assert_eq!(
		Rows.iter().filter(|Row| Row.Kind == "Overlay").count(),

		crate::Support::Expected::Fn("overlays") as usize
	);

	for Index in 1..=crate::Support::Expected::Fn("routes") as usize {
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

	let Policy_Rows = Policy::RouteRecord::Policy_Rows::Fn();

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

use std::path::PathBuf;

use serde_json::Value;
