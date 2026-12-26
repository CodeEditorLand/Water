//! # Events::Ledger::Durable::Store::Read::Session::Cursor: stored session cursor
//!
//! ## Contract
//!
//! - `Struct::Cursor(&self, Session) -> u64`: the stored cursor for `Session`
//!   (0 when never advanced).
//!
//! ## Limits
//!
//! - Reads the in-memory cursor table; no journal replay.

impl Struct {

	/// The stored cursor for `Session` (0 when never advanced).
	pub fn Cursor(&self, Session:u64) -> u64 {
		self.Cursors.get(&Session).copied().unwrap_or(0)
	}
}

use crate::Ledger::Durable::Store::Struct;
