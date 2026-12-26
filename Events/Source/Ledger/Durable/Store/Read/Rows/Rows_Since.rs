//! # Events::Ledger::Durable::Store::Read::Rows::Rows_Since: read rows since a cursor
//!
//! ## Contract
//!
//! - `Struct::Rows_Since(&self, Session, Cursor) -> Result<Vec<Row::Struct>,
//!   String>`: reads rows for `Session` with `Seq >= Cursor`, in sequence
//!   order.
//! - Refuses a row that does not decode (`Row_Decode_Failed`) (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Reads the in-memory table; no journal replay.

impl Struct {

	/// Reads rows for `Session` with `Seq >= Cursor`, in sequence order.
	pub fn Rows_Since(
		&self,

		Session:u64,

		Cursor:u64,
	) -> Result<Vec<crate::Record::Row::Struct>, String> {
		let mut Out:Vec<crate::Record::Row::Struct> = Vec::new();

		for (_, Bytes) in
			self.Events.range((Session, Cursor)..=(Session, u64::MAX))

		{
			Out.push(
				crate::Record::Row::Struct::From_JSON(
					&String::from_utf8_lossy(Bytes.as_slice()),
				)
				.map_err(|Error| format!("Row_Decode_Failed: {}", Error))?,
			);
		}

		Ok(Out)
	}
}

use crate::Ledger::Durable::Store::Struct;
