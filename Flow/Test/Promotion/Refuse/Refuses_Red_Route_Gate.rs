//! # Flow::Test::Promotion::Refuse::Refuses_Red_Route_Gate: Refuses_Red_Route_Gate
//!
//! ## Contract
//!
//! - Leaf `Refuse::Refuses_Red_Route_Gate` of `Flow::Test::Promotion`; the
//!   parent router contract applies.

/// Proves a red route gate is refused before any promotion.
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Prepared::Fn();

	let Path = Dir.join("Coverage.json");

	let mut Coverage = JSON::Read::Fn(&Path).expect("coverage");

	Coverage["route"]["gap"] = json!(["VSCodeAPI/gap"]);

	JSON::Write::Fn(&Path, &Coverage).expect("write coverage");

	let Error = Promotion::Fn(&Dir).expect_err("red gate");

	assert!(Error.contains("Route_Gate"), "{Error}");

	assert!(Error.contains("gap 1"), "{Error}");

	assert_eq!(
		JSON::Read::Fn(&Dir.join("RouteState.json")).expect("ledger")["counts"]
			["ProductTile"],

		json!(0)
	);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Corroboration, Promotion, RouteState};
