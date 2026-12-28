//! # Emit::Test::Route::Fn_Omits_Route_Table_When_Routes_Absent: Proves an absent `routes` section emits no `Route.rs` or `Summary.json` and preserves the existing file count
//!
//! ## Contract
//!
//! - Leaf `Route::Fn_Omits_Route_Table_When_Routes_Absent` of `Emit::Test`; the
//!   parent router contract applies.

/// Proves an absent `routes` section emits no `Route.rs` or `Summary.json` and
/// preserves the existing file count.
#[test]
fn Fn() {

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&["VSCodeAPI/window/showInformationMessage"],

		None,
	);

	assert_eq!(
		Emit::Emit::Fn(&Mountain, &WaterDir).expect("emit"),

		5,

		"1 surface + contract + module + matrix + surfaces"
	);

	let Out = crate::Support::Text::Generated::Fn(&Mountain);

	assert!(!Out.join("Route.rs").exists(), "Route.rs must not be emitted");

	assert!(
		!WaterDir.join("Summary.json").exists(),

		"Summary.json must not be emitted"
	);

	let Module =
		std::fs::read_to_string(Out.join("Module.rs")).expect("module");

	assert!(
		!crate::Support::Text::Squash::Fn(&Module).contains("pubmodRoute;"),

		"Route must not be indexed: {Module}"
	);

	drop(Root);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Emit::Route;
