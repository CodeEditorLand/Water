//! # Addon::Store::Ledger::Record: append one durable row
//!
//! ## Contract
//!
//! - `Fn(Row:Events::Record::Row::Struct) -> Result<(), String>`: appends one
//!   row to the open store; no-op when no store is open.
//! - Refuses a poisoned mutex (`Ledger_Poisoned`) and propagates the
//!   `Events::Ledger::Durable` append error string (mechanism: `Result` and
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate `Row` contents.

/// Appends one row to the durable store when one is open.
pub fn Fn(Row:Events::Record::Row::Struct) -> Result<(), String> {

	let mut Guard = super::Lock::Fn()?;

	let Session = Guard.Session;

	if let Some(Store) = Guard.Store.as_mut() {
		Store.Append(Session, &[Row])?;
	}

	Ok(())
}
