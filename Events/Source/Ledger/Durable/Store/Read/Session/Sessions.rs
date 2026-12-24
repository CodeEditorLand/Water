//! # Events::Ledger::Durable::Store::Read::Session::Sessions: session metadata
//!
//! ## Contract
//!
//! - `Struct::Sessions(&self) -> Vec<(u64, Meta::Struct)>`: session metadata
//!   in session-id order.
//!
//! ## Limits
//!
//! - Clones the metadata rows.

use crate::Ledger::Durable::Meta::Struct as Meta;
use crate::Ledger::Durable::Store::Struct;

impl Struct {
	/// Session metadata in session-id order.
	pub fn Sessions(&self) -> Vec<(u64, Meta)> {
		self.Sessions.iter().map(|(ID, Meta)| (*ID, Meta.clone())).collect()
	}
}
