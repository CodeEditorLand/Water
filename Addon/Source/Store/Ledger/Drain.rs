//! # Addon::Store::Ledger::Drain: drain the durable store
//!
//! ## Contract
//!
//! - `Fn() -> Result<Option<Vec<Events::Record::Row::Struct>>, String>`: drains
//!   rows since the session cursor when a store is open, otherwise returns
//!   `Ok(None)`.
//! - Refuses a poisoned mutex (`Ledger_Poisoned`) and propagates the
//!   `Events::Ledger::Durable` drain error string (mechanism: `Result` and
//!   `?`).
//!
//! ## Limits
//!
//! - `None` means no store is open and the caller should use the in-memory
//!   ring.

/// Drains rows since the session cursor when a store is open; `None` means
/// no store is open and the caller should use the in-memory ring.
pub fn Fn() -> Result<Option<Vec<Events::Record::Row::Struct>>, String> {

	let mut Guard = super::Lock::Fn()?;

	let Session = Guard.Session;

	match Guard.Store.as_mut() {
		Some(Store) => Store.Drain(Session).map(Some),

		None => Ok(None),
	}
}
