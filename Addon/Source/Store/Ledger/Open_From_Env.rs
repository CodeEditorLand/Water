//! # Addon::Store::Ledger::Open_From_Env: open from the environment
//!
//! ## Contract
//!
//! - `Fn() -> Result<(), String>`: opens the store named by
//!   `Events::Ledger::Durable::Env::Fn()` when set, otherwise leaves the
//!   runtime unopened.
//! - Refuses the store open error of `Open::Fn` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - An unset or empty `WATER_EVENTS_STORE` is `Ok(())` without opening.

/// Opens the store from `WATER_EVENTS_STORE` when set and non-empty.
pub fn Fn() -> Result<(), String> {

	match Events::Ledger::Durable::Env::Fn() {
		Some(Path) => super::Open::Fn(&Path.to_string_lossy()),

		None => Ok(()),
	}
}
