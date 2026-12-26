//! # Map::Test::Map::Map::Fn_Augments_Candidates_With_Observed_Surfaces: Fn_Augments_Candidates_With_Observed_Surfaces
//!
//! ## Contract
//!
//! - Leaf `Map::Fn_Augments_Candidates_With_Observed_Surfaces` of
//!   `Map::Test::Map`; the parent router contract applies.

/// Proves observed coverage surfaces augment the candidate map while bare
/// schema symbols are pruned and ignored, and repeated runs write identical
/// bytes.
#[test]
fn Fn() {

	let First = "ExtHostRPC/MainThreadChatAgentsShape2";

	let Second = "VSCodeAPI/comments/createCommentController";

	let (Root, WaterDir) = crate::Support::Setup::Fn(Some(
		"{\"surfaces\":[\"VSCodeAPI/env/openExternal\",\"registerHoverProvider\"]}",
	));

	crate::Support::Write_Coverage::Fn(
		&WaterDir,

		&[Second, First, "registerHoverProvider", Second],
	);

	assert_eq!(Map::Fn(&WaterDir).expect("map written"), 3);

	let Bytes = std::fs::read(crate::Support::Map_Path::Fn(&WaterDir))
		.expect("read map bytes");

	let Value = JSON::Read::Fn(&crate::Support::Map_Path::Fn(&WaterDir))
		.expect("map parses");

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
		std::fs::read(crate::Support::Map_Path::Fn(&WaterDir))
			.expect("read map bytes again"),

		Bytes,

		"repeated map writes must be byte-identical"
	);

	drop(Root);
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use tempfile::TempDir;

use Map::Map;

use Hosted::JSON;
