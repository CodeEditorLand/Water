//! # Events::Ledger::Durable::Store::Read::Event::Last: last event key
//!
//! ## Contract
//!
//! - `Struct::Last(&self) -> Option<(u64, u64)>`: the last event key, used as a
//!   baseline mark before a run.
//!
//! ## Limits
//!
//! - Returns `None` when the ledger is empty.

impl Struct {

	/// The last event key, used as a baseline mark before a run.
	pub fn Last(&self) -> Option<(u64, u64)> {
		self.Events.iter().next_back().map(|(Key, _)| *Key)
	}
}

use crate::Ledger::Durable::Store::Struct;
