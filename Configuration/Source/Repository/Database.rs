//! # Repository::Database: the redb database of Water
//!
//! ## What this is
//!
//! Opens (or creates) `<Root>/water.redb`: the authoritative row store
//! (tables in `Repository::Table`), with the JSON files under `tiles/` and
//! `receipts/` kept as git-reviewable projections.
//!
//! ## What it refuses
//!
//! - A database that cannot be created or opened: returned as `Err`.

use redb::Database;
use std::path::Path;

/// Opens or creates the Water redb database.
pub fn Fn(Root:&Path) -> Result<Database, String> {
	std::fs::create_dir_all(Root).map_err(|Error| Error.to_string())?;

	Database::create(Root.join("water.redb")).map_err(|Error| Error.to_string())
}
