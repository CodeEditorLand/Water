//! # Events::Ledger::Durable::Store::Read::Event::Export: all events
//!
//! ## Contract
//!
//! - `Struct::Export(&self) -> Result<Vec<Event::Struct>, String>`: all events
//!   in deterministic `(session, seq)` order.
//! - Refuses a row decode failure (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Delegates to `Export_After(None)`.

use crate::Ledger::Durable::Event::Struct as Event;
use crate::Ledger::Durable::Store::Struct;

impl Struct {
	/// All events in deterministic `(session, seq)` order.
	pub fn Export(&self) -> Result<Vec<Event>, String> {
		self.Export_After(None)
	}
}
