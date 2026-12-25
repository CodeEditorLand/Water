//! # Emit::Test::Support::Fixture::Setup: Creates a temporary Mountain/Water layout with one dictionary surface, an optional route section and the canonical rever
//!
//! ## Contract
//!
//! - Leaf `Support::Fixture::Setup` of `Emit::Test`; the parent router contract
//!   applies.

/// Creates a temporary Mountain/Water layout with one dictionary surface, an
/// optional route section and the canonical reverse output ledger.
pub(crate) fn Fn(
	Surfaces:&[&str],

	Routes:Option<&[Value]>,
) -> (TempDir, PathBuf, PathBuf) {
	let Root = tempfile::tempdir().expect("temp dir");

	let Mountain = Root.path().join("Element/Mountain");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(Mountain.join("Configuration/Source"))
		.expect("create Mountain");

	std::fs::create_dir_all(WaterDir.join("Map")).expect("create Map");

	let Rows:Vec<String> = Surfaces
		.iter()
		.map(|Item| crate::Support::Fixture::Map_Row::Fn(Item))
		.collect();

	std::fs::write(
		WaterDir.join("Map/Mountain.json"),
		format!("{{\"files\":[{}],\"route\":\"Mountain\"}}", Rows.join(",")),
	)
	.expect("write map");

	let List = Surfaces
		.iter()
		.map(|Item| format!("\"{Item}\""))
		.collect::<Vec<_>>()
		.join(",");

	std::fs::write(
		WaterDir.join("Dictionary.json"),
		format!("{{\"surfaces\":[{List}]}}"),
	)
	.expect("write dictionary");

	crate::Support::Fixture::Write_RouteState::Fn(&WaterDir, Surfaces, Routes);

	std::fs::write(
		WaterDir.join("Reverse.json"),
		serde_json::to_string_pretty(&json!({
			"artifacts": crate::Support::Text::Checked_Artifacts::Fn(),
		}))
		.expect("reverse json"),
	)
	.expect("write reverse ledger");

	(Root, Mountain, WaterDir)
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tempfile::TempDir;
use ::Emit::{Emit, Route};
