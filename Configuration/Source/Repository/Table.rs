//! # LibraryWater::Repository::Table: the redb table definitions
//!
//! ## Contract
//!
//! - `Tile::Const:TableDefinition<&str, &str>`: table `"Tile"`, keyed by
//!   `<Route>/<Surface>`, value canonical tile JSON.
//! - `Receipt::Const:TableDefinition<&str, &str>`: table `"Receipt"`, keyed by
//!   `receipt:<id>`, value receipt JSON.
//! - Refuses nothing: table definitions only (mechanism: constants).
//!
//! ## Limits
//!
//! - Defines names and key/value types only; does not create tables or enforce
//!   key format.
//! - `Receipt` is declared but no code in this crate opens it; receipts are
//!   written as digest files by `Splash::Run`.

#[path = "Table/Receipt.rs"]
pub mod Receipt;

#[path = "Table/Tile.rs"]
pub mod Tile;
