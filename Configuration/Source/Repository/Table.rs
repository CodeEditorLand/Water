//! # LibraryWater::Repository::Table: the redb table definitions
//!
//! ## Contract
//!
//! - `Tile:TableDefinition<&str, &str>`: table `"Tile"`, keyed by
//!   `<Route>/<Surface>`, value canonical tile JSON.
//! - `Receipt:TableDefinition<&str, &str>`: table `"Receipt"`, keyed by
//!   `receipt:<id>`, value receipt JSON.
//! - Refuses nothing: table definitions only (mechanism: constants).
//!
//! ## Limits
//!
//! - Defines names and key/value types only; does not create tables or enforce
//!   key format.
//! - `Receipt` is declared but no code in this crate opens it; receipts are
//!   written as digest files by `Splash::Run`.

use redb::TableDefinition;

/// Tile rows keyed by tile id.
pub const Tile:TableDefinition<&str, &str> = TableDefinition::new("Tile");

/// Receipt rows keyed by receipt id.
pub const Receipt:TableDefinition<&str, &str> = TableDefinition::new("Receipt");
