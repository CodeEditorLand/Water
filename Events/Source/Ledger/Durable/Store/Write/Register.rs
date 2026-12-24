//! # Events::Ledger::Durable::Store::Write::Register: register a session
//!
//! ## Contract
//!
//! - `Struct::Register(&mut self, Meta) -> Result<u64, String>`: registers a
//!   session and returns its id (1-based, increasing), appending one `session`
//!   journal line.
//! - Refuses encode or journal write failures (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Mutates the in-memory tables only after the journal commit succeeds.

use crate::Ledger::Durable::Meta::Struct as Meta;
use crate::Ledger::Durable::Store::Struct;

impl Struct {
	/// Registers a session and returns its id (1-based, increasing).
	pub fn Register(&mut self, Meta:&Meta) -> Result<u64, String> {
		let ID = self.NextSession;

		self.Commit(&format!(
			"{}\n",
			serde_json::to_string(&serde_json::json!({
				"id": ID,
				"op": "session",
				"parser": Meta.Parser,
				"path": Meta.Path,
				"revision": Meta.Revision
			}))
			.map_err(|Error| format!("Events_Encode_Failed: {}", Error))?
		))?;

		self.Sessions.insert(ID, Meta.clone());

		self.NextSession = ID + 1;

		Ok(ID)
	}
}
