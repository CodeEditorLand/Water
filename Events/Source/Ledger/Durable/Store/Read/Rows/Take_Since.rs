//! # Events::Ledger::Durable::Store::Read::Rows::Take_Since: rows and next cursor
//!
//! ## Contract
//!
//! - `Struct::Take_Since(&self, Session, Cursor) -> Result<(Vec<Row::Struct>,
//!   u64), String>`: reads rows since `Cursor` and returns `(rows,
//!   next_cursor)` without mutating the stored cursor.
//! - Refuses a row decode failure (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Delegates row reads to `Rows_Since` and `Last_Seq`.

impl Struct {

	/// Reads rows since `Cursor` and returns `(rows, next_cursor)` without
	/// mutating the stored cursor.
	pub fn Take_Since(
		&self,

		Session:u64,

		Cursor:u64,
	) -> Result<(Vec<crate::Record::Row::Struct>, u64), String> {
		let Rows = self.Rows_Since(Session, Cursor)?;

		Ok((
			Rows,

			self.Last_Seq(Session)
				.map(|Seq| Seq + 1)
				.unwrap_or(Cursor)
				.max(Cursor),
		))
	}
}

use crate::Ledger::Durable::Store::Struct;
