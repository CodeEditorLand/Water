//! # Addon::Store: process-wide durable event store operations
//!
//! ## Contract
//!
//! - `Ledger`: the process's durable store handle (`Open_From_Env`, `Open`,
//!   `Record`, `Drain`, `Flush`).
//! - `Open::Fn`: the `open` napi export.
//! - `Record::Fn`: the `record` napi export.
//! - `Drain::Fn`: the `drain` napi export.
//! - `Flush::Fn`: the `flush` napi export.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Drain;

pub mod Flush;

pub mod Ledger;

pub mod Open;

pub mod Record;
