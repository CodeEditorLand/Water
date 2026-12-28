//! # Events::Ledger::Durable::Store::Lifecycle::Sync: flush the journal
//!
//! ## Contract
//!
//! - `Struct::Sync(&mut self) -> Result<(), String>`: flushes the journal to
//!   disk.
//! - Refuses a sync failure with `Events_Journal_Sync_Failed: <error>`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Syncs the data only.

impl Struct {

	/// Flushes the journal to disk.
	pub fn Sync(&mut self) -> Result<(), String> {
		self.File
			.sync_data()
			.map_err(|Error| format!("Events_Journal_Sync_Failed: {}", Error))
	}
}

use crate::Ledger::Durable::Store::Struct;
