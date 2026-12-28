//! # Events::Ledger::Durable::Meta: session metadata
//!
//! ## Contract
//!
//! - `Struct` holds session metadata stored in the `sessions` table and the
//!   journal: `Revision` (revision of the parser/probe that produced the rows),
//!   `Parser` (parser identity: `probe`, `drain`, ...) and `Path` (source path:
//!   target URL, `pid:<n>`, probe path, ...).
//! - `To_Value(&self) -> serde_json::Value`: the wire object for session
//!   metadata.
//! - `From_Value(Value) -> Result<Self, String>`: parses session metadata from
//!   its wire object; refuses when `revision` or `parser` is missing
//!   (`Session_Revision_Missing`, `Session_Parser_Missing`).
//!
//! ## Limits
//!
//! - `path` defaults to empty when absent.

pub mod From_Value;

pub mod To_Value;

/// Session metadata stored in the `sessions` table and the journal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {

	/// Revision of the parser/probe that produced the rows.
	pub Revision:String,

	/// Parser identity (`probe`, `drain`, ...).
	pub Parser:String,

	/// Source path (target URL, `pid:<n>`, probe path, ...).
	pub Path:String,
}
