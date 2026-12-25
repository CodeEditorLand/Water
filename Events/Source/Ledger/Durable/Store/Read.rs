//! # Events::Ledger::Durable::Store::Read: ledger read methods
//!
//! ## Contract
//!
//! - `Event`: `Struct::Export`, `Struct::Export_After` and `Struct::Last` read
//!   event rows and the baseline mark.
//! - `Rows`: `Struct::Rows_Since`, `Struct::Take_Since`, `Struct::Count` and
//!   `Struct::Count_All` read and count rows for a session.
//! - `Session`: `Struct::Sessions`, `Struct::Cursor` and `Struct::Last_Seq`
//!   read session metadata, stored cursors and sequence bounds.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Event;

pub mod Rows;

pub mod Session;
