//! # Addon::Store::Ledger::Tests: durable ledger round-trip
//!
//! ## Contract
//!
//! - Checks `Record_Then_Drain_Roundtrips_Through_Durable_Store`: rows opened,
//!   recorded, flushed and drained through the durable store survive reopen
//!   with count and cursor preserved.
//! - `Support::Row::Fn` builds the recorded row fixture.
//!
//! ## Limits
//!
//! - Exercises the durable store path only; no napi host required.

/// The recorded row fixture.
mod Support;

/// Rows opened, recorded, flushed and drained survive reopen.
mod Record_Then_Drain_Roundtrips_Through_Durable_Store;
