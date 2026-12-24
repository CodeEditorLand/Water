//! # Addon::Store::Ledger: the process's durable store handle
//!
//! ## Contract
//!
//! - `Open_From_Env::Fn() -> Result<(), String>`: opens the store named by
//!   `Events::Ledger::Durable::Env::Fn()` when set, otherwise leaves the
//!   runtime unopened.
//! - `Open::Fn(Path:&str) -> Result<(), String>`: trims `Path`; an empty path
//!   returns `Ok` without opening, the same path is a no-op, and any other
//!   path opens the store and registers a `probe` session (`Path`
//!   `pid:<pid>`, `Revision` `"1"`), replacing any prior store.
//! - `Record::Fn(Row:Events::Record::Row::Struct) -> Result<(), String>`:
//!   appends one row to the open store; no-op when no store is open.
//! - `Drain::Fn() -> Result<Option<Vec<Events::Record::Row::Struct>>, String>`:
//!   drains rows since the session cursor when a store is open, otherwise
//!   returns `Ok(None)`.
//! - `Flush::Fn() -> Result<(), String>`: syncs the open journal; no-op when no
//!   store is open.
//! - `MUST` serialize access through one process-wide `Mutex` initialized once
//!   by `OnceLock`.
//! - Refuses a poisoned mutex as `Err("Ledger_Poisoned")` (mechanism: `Result`
//!   from `Mutex::lock`).
//! - Refuses store open, register, append, drain, or sync failures by
//!   propagating the `Events::Ledger::Durable` error string (mechanism:
//!   `Result` and `?`).
//! - Declares the `Store` category router and re-exports it so
//!   `Ledger::<Child>` keeps naming every child directly; the
//!   `#[cfg(test)] mod Tests` stays private at this level.
//!
//! ## Limits
//!
//! - Does not create a store when `WATER_EVENTS_STORE` is unset or empty;
//!   callers then fall back to the in-memory ring.
//! - Does not close or remove the previous store when `Open` switches to a
//!   different path.
//! - Does not validate `Row` contents or recover from a poisoned mutex.

pub mod Store;

pub use Store::*;

#[cfg(test)]
mod Tests;
