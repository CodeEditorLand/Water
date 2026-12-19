//! # Map::Test::Map: dictionary refusal and map generation contract
//!
//! ## Contract
//!
//! - `Setup(Dictionary) -> (TempDir, PathBuf)`: builds a `WaterDir` holding an
//!   optional `dictionary.json`.
//! - `Map_Path(WaterDir) -> PathBuf`: `<WaterDir>/Map/Mountain.json`.
//! - Proves a missing, malformed or empty-`surfaces` `dictionary.json` is
//!   refused with `Dictionary_Missing` and writes no map.
//! - Proves a valid dictionary yields sorted unique exact rows with
//!   `surface`, `candidate`, `tile`, `match` and `score` only, no file or
//!   manual provenance, and returns the row count.
//!
//! ## Limits
//!
//! - Fixture tests only; they do not scan a Mountain tree or read a real
//!   schema.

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

use std::{collections::BTreeSet, path::{Path, PathBuf}};

use tempfile::TempDir;
use ::Map::{JSON, Map};

/// Builds a temporary `WaterDir` with an optional `dictionary.json`.
fn Setup(Dictionary:Option<&str>) -> (TempDir, PathBuf) {
	let Root = tempfile::tempdir().expect("temp dir");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(&WaterDir).expect("create WaterDir");

	if let Some(Text) = Dictionary {
		std::fs::write(WaterDir.join("dictionary.json"), Text)
			.expect("write dictionary");
	}

	(Root, WaterDir)
}

/// The map output path `<WaterDir>/Map/Mountain.json`.
fn Map_Path(WaterDir:&Path) -> PathBuf {
	WaterDir.join("Map").join("Mountain.json")
}

/// Proves `Map::Fn` refuses a missing dictionary and writes no map.
#[test]
fn Fn_Refuses_Missing_Dictionary() {
	let (Root, WaterDir) = Setup(None);

	let Error = Map::Fn(&WaterDir).expect_err("must refuse");

	assert_eq!(Error, "Dictionary_Missing");

	assert!(
		!Map_Path(&WaterDir).exists(),
		"no map may be written without a dictionary"
	);

	drop(Root);
}

/// Proves an empty `surfaces` list is refused as `Dictionary_Missing`.
#[test]
fn Fn_Refuses_Empty_Surfaces() {
	let (Root, WaterDir) = Setup(Some("{\"surfaces\":[]}"));

	let Error = Map::Fn(&WaterDir).expect_err("must refuse");

	assert_eq!(Error, "Dictionary_Missing");

	assert!(!Map_Path(&WaterDir).exists());

	drop(Root);
}

/// Proves malformed `dictionary.json` text is refused as `Dictionary_Missing`.
#[test]
fn Fn_Refuses_Malformed_Dictionary() {
	let (Root, WaterDir) = Setup(Some("not json"));

	let Error = Map::Fn(&WaterDir).expect_err("must refuse");

	assert_eq!(Error, "Dictionary_Missing");

	assert!(!Map_Path(&WaterDir).exists());

	drop(Root);
}

/// Proves dictionary surfaces yield sorted unique exact schema rows with no
/// file or manual provenance.
#[test]
fn Fn_Writes_Schema_Derived_Exact_Rows() {
	let First = "VSCodeAPI/languages/registerHoverProvider";

	let Second = "VSCodeAPI/tasks/fetchTasks";

	let Dictionary = format!(
		"{{\"surfaces\":[\"{Second}\",\"{First}\",\"{Second}\"]}}"
	);

	let (Root, WaterDir) = Setup(Some(&Dictionary));

	let Count = Map::Fn(&WaterDir).expect("map written");

	assert_eq!(Count, 2);

	let Value = JSON::Read(&Map_Path(&WaterDir)).expect("map parses");

	let Rows = Value
		.get("files")
		.and_then(|Item| Item.as_array())
		.expect("files array");

	assert_eq!(Rows.len(), 2);

	let Surfaces:Vec<&str> = Rows
		.iter()
		.map(|Row| {
			Row.get("surface")
				.and_then(|Item| Item.as_str())
				.expect("surface")
		})
		.collect();

	assert_eq!(Surfaces, vec![First, Second]);

	for Row in Rows.iter() {
		let Surface = Row
			.get("surface")
			.and_then(|Item| Item.as_str())
			.expect("surface");

		let Keys:BTreeSet<&str> = Row
			.as_object()
			.expect("row object")
			.keys()
			.map(|Key| Key.as_str())
			.collect();

		assert_eq!(
			Keys,
			BTreeSet::from(["candidate", "match", "score", "surface", "tile"])
		);

		assert_eq!(
			Row.get("candidate").and_then(|Item| Item.as_str()),
			Some(Surface)
		);

		assert_eq!(
			Row.get("tile").and_then(|Item| Item.as_str()),
			Some(format!("Mountain/{Surface}").as_str())
		);

		assert_eq!(
			Row.get("match").and_then(|Item| Item.as_str()),
			Some("exact")
		);

		assert_eq!(Row.get("score").and_then(|Item| Item.as_u64()), Some(1));
	}

	drop(Root);
}
