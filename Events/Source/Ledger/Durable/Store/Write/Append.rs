//! # Events::Ledger::Durable::Store::Write::Append: append a row batch
//!
//! ## Contract
//!
//! - `Struct::Append(&mut self, Session, Rows) -> Result<Vec<u64>, String>`:
//!   commits a batch of rows to `Session` in one journal write and returns the
//!   sequence numbers assigned to the rows.
//! - Refuses an unregistered session (`Session_Unknown`) and an encode or
//!   journal write failure (mechanism: `Result`).
//!
//! ## Limits
//!
//! - An empty batch returns `Ok(Vec::new())` without writing.

impl Struct {

	/// Appends a batch of rows to `Session` in one journal write; returns the
	/// sequence numbers assigned to the rows.
	pub fn Append(
		&mut self,

		Session:u64,

		Rows:&[crate::Record::Row::Struct],
	) -> Result<Vec<u64>, String> {
		if !self.Sessions.contains_key(&Session) {
			return Err("Session_Unknown".into());
		}

		if Rows.is_empty() {
			return Ok(Vec::new());
		}

		let mut Seq = self.NextSeq.get(&Session).copied().unwrap_or(0);

		let mut Lines = String::new();

		let mut Seqs = Vec::with_capacity(Rows.len());

		let mut Encoded:Vec<(u64, String)> = Vec::with_capacity(Rows.len());

		for Row in Rows {
			let Text = Row.To_JSON();

			Lines.push_str(
				&serde_json::to_string(&serde_json::json!({
					"op": "event",
					"row": Row.To_Value(),
					"seq": Seq,
					"session": Session
				}))
				.map_err(|Error| format!("Events_Encode_Failed: {}", Error))?,
			);

			Lines.push('\n');

			Seqs.push(Seq);

			Encoded.push((Seq, Text));

			Seq += 1;
		}

		self.Commit(&Lines)?;

		for (RowSeq, Text) in Encoded {
			self.Events.insert((Session, RowSeq), Text.into_bytes());
		}

		self.NextSeq.insert(Session, Seq);

		Ok(Seqs)
	}
}

use crate::Ledger::Durable::Store::Struct;
