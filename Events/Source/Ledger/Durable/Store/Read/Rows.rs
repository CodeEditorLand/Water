//! # Events::Ledger::Durable::Store::Read::Rows: row readers and counters
//!
//! ## Contract
//!
//! - Declares `Rows_Since`, `Take_Since`, `Count` and `Count_All`, the session
//!   row readers and counters on `Struct`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Count;

pub mod Count_All;

pub mod Rows_Since;

pub mod Take_Since;
