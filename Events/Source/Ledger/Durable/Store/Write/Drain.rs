//! # Events::Ledger::Durable::Store::Write::Drain: drain a session
//!
//! ## Contract
//!
//! - `Struct::Drain(&mut self, Session) -> Result<Vec<Row::Struct>, String>`:
//!   drains rows for `Session` since its stored cursor, advancing and
//!   persisting the cursor.
//! - Refuses a row decode failure or journal write failure (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not validate that the session was registered.

impl Struct {

	/// Drains rows for `Session` since its stored cursor, advancing and
	/// persisting the cursor.
	pub fn Drain(
		&mut self,

		Session:u64,
	) -> Result<Vec<crate::Record::Row::Struct>, String> {
		let Cursor = self.Cursor(Session);

		let (Rows, Next) = self.Take_Since(Session, Cursor)?;

		if Next != Cursor {
			self.Set_Cursor(Session, Next)?;
		}

		Ok(Rows)
	}
}

use crate::Ledger::Durable::Store::Struct;
