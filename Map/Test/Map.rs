//! # WaterMap::Test::Map: dictionary refusal and map generation contract
//!
//! ## What this is
//!
//! Fixture-based tests for the Map generator: a missing, malformed or
//! empty-surfaces `dictionary.json` fails loudly with `Dictionary_Missing`
//! instead of silently producing an all-`none` map; a valid dictionary yields
//! a map with exact candidate/surface names.
//!
//! ## What it refuses
//!
//! - Any silent empty-dictionary map or missing refusal: the test fails.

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

use tempfile::TempDir;
use WaterMap::{JSON, Map};

fn Setup(
	Files:&[&str],
	Dictionary:Option<&str>,
) -> (TempDir, PathBuf, PathBuf) {
	let Root = tempfile::tempdir().expect("temp dir");

	let Mountain = Root.path().join("Element/Mountain");

	let Source = Mountain.join("Configuration").join("Source");

	std::fs::create_dir_all(&Source).expect("create Source");

	for Item in Files {
		let Path = Source.join(Item);

		if let Some(Parent) = Path.parent() {
			std::fs::create_dir_all(Parent).expect("create parent");
		}

		std::fs::write(Path, "// fixture").expect("write fixture");
	}

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(&WaterDir).expect("create WaterDir");

	if let Some(Text) = Dictionary {
		std::fs::write(WaterDir.join("dictionary.json"), Text)
			.expect("write dictionary");
	}

	(Root, Mountain, WaterDir)
}

fn Map_Path(WaterDir:&Path) -> PathBuf {
	WaterDir.join("maps").join("Mountain.json")
}

#[test]
fn Fn_Refuses_Missing_Dictionary() {
	let (Root, Mountain, WaterDir) = Setup(&["hoverProvider.rs"], None);

	let Error = Map::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert_eq!(Error, "Dictionary_Missing");

	assert!(
		!Map_Path(&WaterDir).exists(),
		"no map may be written without a dictionary"
	);

	drop(Root);
}

#[test]
fn Fn_Refuses_Empty_Surfaces() {
	let (Root, Mountain, WaterDir) =
		Setup(&["hoverProvider.rs"], Some("{\"surfaces\":[]}"));

	let Error = Map::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert_eq!(Error, "Dictionary_Missing");

	assert!(!Map_Path(&WaterDir).exists());

	drop(Root);
}

#[test]
fn Fn_Refuses_Malformed_Dictionary() {
	let (Root, Mountain, WaterDir) =
		Setup(&["hoverProvider.rs"], Some("not json"));

	let Error = Map::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert_eq!(Error, "Dictionary_Missing");

	assert!(!Map_Path(&WaterDir).exists());

	drop(Root);
}

#[test]
fn Fn_Writes_Exact_Candidate_From_Dictionary() {
	let Surface = "VSCodeAPI/languages/registerHoverProvider";

	let Dictionary = format!("{{\"surfaces\":[\"{Surface}\"]}}");

	let (Root, Mountain, WaterDir) =
		Setup(&["registerHoverProvider.rs"], Some(&Dictionary));

	let Count = Map::Fn(&Mountain, &WaterDir).expect("map written");

	assert_eq!(Count, 1);

	let Value = JSON::Read(&Map_Path(&WaterDir)).expect("map parses");

	let Rows = Value
		.get("files")
		.and_then(|Item| Item.as_array())
		.expect("files array");

	assert_eq!(Rows.len(), 1);

	assert_eq!(
		Rows[0].get("candidate").and_then(|Item| Item.as_str()),
		Some(Surface)
	);

	assert_eq!(
		Rows[0].get("match").and_then(|Item| Item.as_str()),
		Some("fuzzy")
	);

	drop(Root);
}
