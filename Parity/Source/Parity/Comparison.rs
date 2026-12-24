//! # Parity::Parity::Comparison: contract, differential, oracle, replay and UI comparisons
//!
//! Router for the contract, cross-process, differential, entry, oracle, replay
//! and UI children; each child owns its contract.

#[path = "Contract.rs"]
pub mod Contract;

#[path = "CrossProcess.rs"]
pub mod CrossProcess;

#[path = "Differential.rs"]
pub mod Differential;

#[path = "Fn.rs"]
pub mod Fn;

#[path = "Oracle.rs"]
pub mod Oracle;

#[path = "Replay.rs"]
pub mod Replay;

#[path = "UI.rs"]
pub mod UI;
