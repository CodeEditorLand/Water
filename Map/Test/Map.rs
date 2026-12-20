//! # Map::Test::Map: dictionary refusal and map generation contract
//!
//! ## Contract
//!
//! - `Setup(Dictionary) -> (TempDir, PathBuf)`: builds a `WaterDir` holding an
//!   optional `Dictionary.json`.
//! - `Map_Path(WaterDir) -> PathBuf`: `<WaterDir>/Map/Mountain.json`.
//! - Proves a missing, malformed or empty-`surfaces` `Dictionary.json` is
//!   refused with `Dictionary_Missing` and writes no map.
//! - Proves a valid dictionary yields sorted unique exact rows with `surface`,
//!   `candidate`, `tile`, `match` and `score` only, no file or manual
//!   provenance, and returns the row count.
//! - Proves observed surfaces from `Coverage.json` augment the candidate
//!   dictionary (`ExtHostRPC/MainThreadChatAgentsShape2` and
//!   `VSCodeAPI/comments/createCommentController`), bare schema symbols are
//!   pruned and ignored, repeated runs are byte-identical, and malformed
//!   coverage is refused.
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

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use tempfile::TempDir;
use ::Map::Map;
use Hosted::JSON;

/// Builds a temporary `WaterDir` with an optional `Dictionary.json`.
fn Setup(Dictionary:Option<&str>) -> (TempDir, PathBuf) {
	let Root = tempfile::tempdir().expect("temp dir");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(&WaterDir).expect("create WaterDir");

	if let Some(Text) = Dictionary {
		std::fs::write(WaterDir.join("Dictionary.json"), Text)
			.expect("write dictionary");
	}

	(Root, WaterDir)
}

/// The map output path `<WaterDir>/Map/Mountain.json`.
fn Map_Path(WaterDir:&Path) -> PathBuf {
	WaterDir.join("Map").join("Mountain.json")
}

/// Writes `<WaterDir>/Coverage.json` with a top-level `observed` array.
fn Write_Coverage(WaterDir:&Path, Observed:&[&str]) {
	JSON::Write(
		&WaterDir.join("Coverage.json"),
		&serde_json::json!({ "observed": Observed }),
	)
	.expect("write Coverage.json");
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

/// Proves malformed `Dictionary.json` text is refused as `Dictionary_Missing`.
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

	let Dictionary =
		format!("{{\"surfaces\":[\"{Second}\",\"{First}\",\"{Second}\"]}}");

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
			Row.get("surface").and_then(|Item| Item.as_str()).expect("surface")
		})
		.collect();

	assert_eq!(Surfaces, vec![First, Second]);

	for Row in Rows.iter() {
		let Surface =
			Row.get("surface").and_then(|Item| Item.as_str()).expect("surface");

		let Keys:BBTreeSet<&str> = Row
			.as_object()
			.expect("row object")
			.keys()
			.map(|Key| Key.as_str())
			.collect();

		assert_eq!(
			Keys,
			BBTreeSet::from(["candidate", "match", "score", "surface", "tile"])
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

/// Proves observed coverage surfaces augment the candidate map while bare
/// schema symbols are pruned and ignored, and repeated runs write identical
/// bytes.
#[test]
fn Fn_Augments_Candidates_With_Observed_Surfaces() {
	let First = "ExtHostRPC/MainThreadChatAgentsShape2";

	let Second = "VSCodeAPI/comments/createCommentController";

	let Dictionary = "{\"surfaces\":[\"VSCodeAPI/env/openExternal\",\"registerHoverProvider\"]}";

	let (Root, WaterDir) = Setup(Some(Dictionary));

	Write_Coverage(
		&WaterDir,
		&[Second, First, "registerHoverProvider", Second],
	);

	let Count = Map::Fn(&WaterDir).expect("map written");

	assert_eq!(Count, 3);

	let Bytes = std::fs::read(Map_Path(&WaterDir)).expect("read map bytes");

	let Value = JSON::Read(&Map_Path(&WaterDir)).expect("map parses");

	let Rows = Value
		.get("files")
		.and_then(|Item| Item.as_array())
		.expect("files array");

	let Surfaces:Vec<&str> = Rows
		.iter()
		.map(|Row| {
			Row.get("surface").and_then(|Item| Item.as_str()).expect("surface")
		})
		.collect();

	assert_eq!(Surfaces, vec![First, Second, "VSCodeAPI/env/openExternal"]);

	assert!(
		!Surfaces.contains(&"registerHoverProvider"),
		"bare schema symbol must not reach the map"
	);

	for Expected in [First, Second] {
		let Row = Rows
			.iter()
			.find(|Row| {
				Row.get("surface").and_then(|Item| Item.as_str())
					== Some(Expected)
			})
			.expect("observed row present");

		assert_eq!(
			Row.get("candidate").and_then(|Item| Item.as_str()),
			Some(Expected)
		);

		assert_eq!(
			Row.get("tile").and_then(|Item| Item.as_str()),
			Some(format!("Mountain/{Expected}").as_str())
		);

		assert_eq!(
			Row.get("match").and_then(|Item| Item.as_str()),
			Some("exact")
		);

		assert_eq!(Row.get("score").and_then(|Item| Item.as_u64()), Some(1));
	}

	assert_eq!(Map::Fn(&WaterDir).expect("map again"), 3);

	assert_eq!(
		std::fs::read(Map_Path(&WaterDir)).expect("read map bytes again"),
		Bytes,
		"repeated map writes must be byte-identical"
	);

	drop(Root);
}

/// Proves malformed `Coverage.json` is refused instead of silently ignored.
#[test]
fn Fn_Refuses_Malformed_Coverage() {
	let (Root, WaterDir) = Setup(Some("{\"surfaces\":[\"A/B\"]}"));

	std::fs::write(WaterDir.join("Coverage.json"), "not json")
		.expect("write malformed coverage");

	let Error = Map::Fn(&WaterDir).expect_err("must refuse");

	assert!(Error.starts_with("Coverage_Unreadable:"), "{Error}");

	assert!(!Map_Path(&WaterDir).exists());

	drop(Root);
}
