//! # Emit::Test::Support::Fixture::Write_Map: Writes `<WaterDir>/Map/Mountain.json` with the given row list and keeps the fixture ledger in sync with those rows as `P
//!
//! ## Contract
//!
//! - Leaf `Support::Fixture::Write_Map` of `Emit::Test`; the parent router
//!   contract applies.

/// Writes `<WaterDir>/Map/Mountain.json` with the given row list and keeps the
/// fixture ledger in sync with those rows as `ProductTile`.
pub(crate) fn Fn(WaterDir:&Path, Rows:&[String]) {
	std::fs::write(
		WaterDir.join("Map/Mountain.json"),
		format!("{{\"files\":[{}],\"route\":\"Mountain\"}}", Rows.join(",")),
	)
	.expect("write map");

	crate::Support::Fixture::Write_RouteState::Fn(
		WaterDir,
		&crate::Support::Fixture::Row_Candidates::Fn(Rows),
	);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
