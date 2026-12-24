//! # Events::Ledger::Durable::Store::Read::Session: session metadata readers
//!
//! ## Contract
//!
//! - Declares `Sessions`, `Cursor` and `Last_Seq`, the session metadata,
//!   cursor and sequence readers on `Struct`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Cursor;

pub mod Last_Seq;

pub mod Sessions;
