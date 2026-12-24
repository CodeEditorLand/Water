//! # LibraryWater::Repository::Table::Tile: the Tile table definition
//!
//! ## Contract
//!
//! - `Const:TableDefinition<&str, &str>`: table `"Tile"`, keyed by
//!   `<Route>/<Surface>`, value canonical tile JSON.
//!
//! ## Limits
//!
//! - A constant definition; it does not create the table.

/// Tile rows keyed by tile id.
pub const Const:TableDefinition<&str, &str> = TableDefinition::new("Tile");

use redb::TableDefinition;
