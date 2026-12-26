//! # Map::Test::Map::Map::Fn_Writes_Schema_Derived_Exact_Rows: Fn_Writes_Schema_Derived_Exact_Rows
//!
//! ## Contract
//!
//! - Leaf `Map::Fn_Writes_Schema_Derived_Exact_Rows` of `Map::Test::Map`; the
//!   parent router contract applies.

/// Proves dictionary surfaces yield sorted unique exact schema rows with no
/// file or manual provenance.
#[test]
fn Fn() {

	let First = "VSCodeAPI/languages/registerHoverProvider";

	let Second = "VSCodeAPI/tasks/fetchTasks";

	let Dictionary =
		format!("{{\"surfaces\":[\"{Second}\",\"{First}\",\"{Second}\"]}}");

	let (Root, WaterDir) = crate::Support::Setup::Fn(Some(&Dictionary));

	assert_eq!(Map::Fn(&WaterDir).expect("map written"), 2);

	let Value = JSON::Read::Fn(&crate::Support::Map_Path::Fn(&WaterDir))
		.expect("map parses");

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

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use tempfile::TempDir;

use Map::Map;

use Hosted::JSON;
