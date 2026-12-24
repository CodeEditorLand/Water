//! # Events::Ledger::Durable::Store::Lifecycle::Replay: replay the journal
//!
//! ## Contract
//!
//! - `Struct::Replay(&mut self, Text)`: replays journal lines into the
//!   tables; malformed/truncated lines are ignored so a crash-torn tail does
//!   not block reopening.
//!
//! ## Limits
//!
//! - Silently ignores malformed lines and does not report them.

impl Struct {
	/// Replays journal lines into the tables; malformed/truncated lines are
	/// ignored so a crash-torn tail does not block reopening.
	pub(super) fn Replay(&mut self, Text:&str) {
		for Line in Text.lines() {
			let Line = Line.trim();

			if Line.is_empty() {
				continue;
			}

			let Ok(Value) = serde_json::from_str::<serde_json::Value>(Line)
			else {
				continue;
			};

			match Value.get("op").and_then(|Item| Item.as_str()) {
				Some("session") => {
					let Some(ID) =
						Value.get("id").and_then(|Item| Item.as_u64())
					else {
						continue;
					};

					let Ok(Meta) = Meta::From_Value(&Value) else {
						continue;
					};

					if ID >= self.NextSession {
						self.NextSession = ID + 1;
					}

					self.Sessions.insert(ID, Meta);
				},

				Some("event") => {
					let Some(Session) =
						Value.get("session").and_then(|Item| Item.as_u64())
					else {
						continue;
					};

					let Some(Seq) =
						Value.get("seq").and_then(|Item| Item.as_u64())
					else {
						continue;
					};

					let Some(Row_Value) = Value.get("row") else {
						continue;
					};

					let Ok(Row) =
						crate::Record::Row::Struct::From_Value(Row_Value)
					else {
						continue;
					};

					self.Events
						.insert((Session, Seq), Row.To_JSON().into_bytes());

					let Next = Seq + 1;

					let Entry =
						self.NextSeq.get(&Session).copied().unwrap_or(0);

					if Next > Entry {
						self.NextSeq.insert(Session, Next);
					}
				},

				Some("cursor") => {
					let Some(Session) =
						Value.get("session").and_then(|Item| Item.as_u64())
					else {
						continue;
					};

					let Some(Cursor) =
						Value.get("cursor").and_then(|Item| Item.as_u64())
					else {
						continue;
					};

					self.Cursors.insert(Session, Cursor);
				},

				_ => {},
			}
		}
	}
}

use crate::Ledger::Durable::Meta::Struct as Meta;
use crate::Ledger::Durable::Store::Struct;
