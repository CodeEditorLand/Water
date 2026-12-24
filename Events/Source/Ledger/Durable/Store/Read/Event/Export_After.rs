//! # Events::Ledger::Durable::Store::Read::Event::Export_After: events after a mark
//!
//! ## Contract
//!
//! - `Struct::Export_After(&self, Mark) -> Result<Vec<Event::Struct>,
//!   String>`: events strictly after `Mark` in deterministic `(session, seq)`
//!   order.
//! - Refuses a row decode failure (`Row_Decode_Failed`) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Decodes every row after the mark; no incremental cache.

impl Struct {
	/// Events strictly after `Mark` in deterministic `(session, seq)` order.
	pub fn Export_After(
		&self,

		Mark:Option<(u64, u64)>,
	) -> Result<Vec<Event>, String> {
		let mut Out:Vec<Event> = Vec::new();

		for (Key, Bytes) in self.Events.iter() {
			if let Some(Mark) = Mark {
				if *Key <= Mark {
					continue;
				}
			}

			Out.push(Event {
				Row:crate::Record::Row::Struct::From_JSON(&String::from_utf8_lossy(
					Bytes.as_slice(),
				))
				.map_err(|Error| format!("Row_Decode_Failed: {}", Error))?,
				Seq:Key.1,
				Session:Key.0,
			});
		}

		Ok(Out)
	}
}

use crate::Ledger::Durable::Event::Struct as Event;
use crate::Ledger::Durable::Store::Struct;
