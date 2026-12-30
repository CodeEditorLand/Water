//! # Events::Ledger::Durable::Store::Read::Rows::Count: rows in one session
//!
//! ## Contract
//!
//! - `Struct::Count(&self, Session) -> usize`: number of rows stored for
//!   `Session`.
//!
//! ## Limits
//!
//! - Counts the in-memory table range; no journal replay.

impl Struct {

	/// Number of rows stored for `Session`.
	pub fn Count(&self, Session:u64) -> usize {
		self.Events.range((Session, 0)..=(Session, u64::MAX)).count()
	}
}

use crate::Ledger::Durable::Store::Struct;
