//! # Addon::Store::Ledger::Flush: sync the durable journal
//!
//! ## Contract
//!
//! - `Fn() -> Result<(), String>`: syncs the open journal; no-op when no store
//!   is open.
//! - Refuses a poisoned mutex (`Ledger_Poisoned`) and propagates the
//!   `Events::Ledger::Durable` sync error string (mechanism: `Result` and
//!   `?`).
//!
//! ## Limits
//!
//! - Does not append rows or open a store.

/// Syncs the journal when a store is open.
pub fn Fn() -> Result<(), String> {
	let mut Guard = super::Lock::Fn()?;

	if let Some(Store) = Guard.Store.as_mut() {
		Store.Sync()?;
	}

	Ok(())
}
