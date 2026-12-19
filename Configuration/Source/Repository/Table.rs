//! # Repository::Table: the redb table definitions
//!
//! ## What this is
//!
//! `Tiles` (`<Route>/<Surface>` → canonical JSON) and `Receipts`
//! (`receipt:<id>` → receipt JSON).
//!
//! ## What it refuses
//!
//! - Nothing: constants.

use redb::TableDefinition;

/// Tile rows keyed by tile id.
pub const Tiles:TableDefinition<&str, &str> = TableDefinition::new("Tiles");

/// Receipt rows keyed by receipt id.
pub const Receipts:TableDefinition<&str, &str> =
	TableDefinition::new("Receipts");
