//! # Events::Ledger::Durable::Store::Write::Set_Cursor: persist a session cursor
//!
//! ## Contract
//!
//! - `Struct::Set_Cursor(&mut self, Session, Cursor) -> Result<(), String>`:
//!   persists the cursor for `Session` in the journal.
//! - Refuses encode or journal write failures (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not validate that the session was registered.

impl Struct {

	/// Persists the cursor for `Session` in the journal.
	pub fn Set_Cursor(
		&mut self,

		Session:u64,

		Cursor:u64,
	) -> Result<(), String> {
		self.Commit(&format!(
			"{}\n",

			serde_json::to_string(&serde_json::json!({
				"cursor": Cursor,
				"op": "cursor",
				"session": Session
			}))
			.map_err(|Error| format!("Events_Encode_Failed: {}", Error))?
		))?;

		self.Cursors.insert(Session, Cursor);

		Ok(())
	}
}

use crate::Ledger::Durable::Store::Struct;
