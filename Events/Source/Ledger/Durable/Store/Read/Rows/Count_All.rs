//! # Events::Ledger::Durable::Store::Read::Rows::Count_All: rows across sessions
//!
//! ## Contract
//!
//! - `Struct::Count_All(&self) -> usize`: number of rows stored across every
//!   session.
//!
//! ## Limits
//!
//! - Counts the in-memory table length; no journal replay.

impl Struct {

	/// Number of rows stored across every session.
	pub fn Count_All(&self) -> usize { self.Events.len() }
}

use crate::Ledger::Durable::Store::Struct;
