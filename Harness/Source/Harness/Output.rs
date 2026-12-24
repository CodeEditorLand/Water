//! # Harness::Harness::Output: events JSON, live socket reader, logs and probe path
//!
//! ## Contract
//!
//! - Declares the output modules: `Events` (returned events JSON and ledger
//!   merge), `Live` (live socket reader feeding the ledger), `Logs` (copy
//!   server/ext-host logs) and `Probe` (resolve the probe addon path).
//! - Each module owns its own contract and refusals; `Supervisor` owns the
//!   stage order.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Events;

pub mod Live;

pub mod Logs;

pub mod Probe;
