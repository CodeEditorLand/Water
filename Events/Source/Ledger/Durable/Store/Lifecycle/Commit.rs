//! # Events::Ledger::Durable::Store::Lifecycle::Commit: append and sync journal text
//!
//! ## Contract
//!
//! - `Struct::Commit(&mut self, Text) -> Result<(), String>`: appends journal
//!   text and syncs it; truncates the file back on failure.
//! - Refuses journal metadata or write failures with `Events_Journal_*` error
//!   text (mechanism: `Result`).
//!
//! ## Limits
//!
//! - A failed truncate is ignored.

impl Struct {

	/// Appends journal text and syncs it; truncates the file back on failure.
	pub(in crate::Ledger::Durable::Store) fn Commit(
		&mut self,

		Text:&str,
	) -> Result<(), String> {
		let Start = self
			.File
			.metadata()
			.map_err(|Error| {
				format!("Events_Journal_Metadata_Failed: {}", Error)
			})?
			.len();

		let Outcome = self
			.File
			.write_all(Text.as_bytes())
			.and_then(|_| self.File.sync_data());

		if let Err(Error) = Outcome {
			let _ = self.File.set_len(Start);

			return Err(format!("Events_Journal_Write_Failed: {}", Error));
		}

		Ok(())
	}
}

use std::io::Write;

use crate::Ledger::Durable::Store::Struct;
