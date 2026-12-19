//! # Repository::Table: the redb table definitions
//!
//! ## What this is
//!
//! `Tile` (`<Route>/<Surface>` → canonical JSON) and `Receipt`
//! (`receipt:<id>` → receipt JSON).
//!
//! ## What it refuses
//!
//! - Nothing: constants.

use redb::TableDefinition;

/// Tile rows keyed by tile id.
pub const Tile:TableDefinition<&str, &str> = TableDefinition::new("Tile");

/// Receipt rows keyed by receipt id.
pub const Receipt:TableDefinition<&str, &str> = TableDefinition::new("Receipt");
