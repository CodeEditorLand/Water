//! # Events::Record: event row shape and serialization
//!
//! ## Contract
//!
//! - `Row::Struct`: one observed call (the wire shape every ledger stores).
//! - `Serialize::Fn(Rows)`: rows to JSON array text.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Row;

pub mod Serialize;
