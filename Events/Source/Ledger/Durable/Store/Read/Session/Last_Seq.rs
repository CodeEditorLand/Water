//! # Events::Ledger::Durable::Store::Read::Session::Last_Seq: highest session sequence
//!
//! ## Contract
//!
//! - `Struct::Last_Seq(&self, Session) -> Option<u64>`: the highest sequence
//!   stored for `Session`, if any.
//!
//! ## Limits
//!
//! - Returns `None` when the session has no rows.

impl Struct {

	/// The highest sequence stored for `Session`, if any.
	pub fn Last_Seq(&self, Session:u64) -> Option<u64> {
		self.Events
			.range((Session, 0)..=(Session, u64::MAX))
			.next_back()
			.map(|(Key, _)| Key.1)
	}
}

use crate::Ledger::Durable::Store::Struct;
