//! # LibraryWater::Repository::Table::Receipt: the Receipt table definition
//!
//! ## Contract
//!
//! - `Const:TableDefinition<&str, &str>`: table `"Receipt"`, keyed by
//!   `receipt:<id>`, value receipt JSON.
//!
//! ## Limits
//!
//! - A constant definition; no code in this crate opens it.

use redb::TableDefinition;

/// Receipt rows keyed by receipt id.
pub const Const:TableDefinition<&str, &str> = TableDefinition::new("Receipt");
