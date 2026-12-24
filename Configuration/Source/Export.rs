//! # Water::Export: Water's custom export dialect
//!
//! ## Contract
//!
//! - `DIALECT::Const`: `water.parity@0.1|surface,route,ledger`, the dialect
//!   Water owns for its parity surfaces, routes and ledgers.
//! - `EXPORTS::Const`: the payload contracts for `surface`, `route` and
//!   `ledger`, in the Exchange `operation|inputs|outputs|requires|provides`
//!   grammar.
//! - `MUST` keep the value parseable by
//!   `Composite::Vocabulary::Dialect::Dialect::Struct::Parse`.
//!
//! ## Limits
//!
//! - Declaration only: Exchange scans these constants from source; they are not
//!   a runtime registry.

/// Water's custom export dialect.
#[path = "Export/DIALECT.rs"]
pub mod DIALECT;

/// Water's custom export payloads.
#[path = "Export/EXPORTS.rs"]
pub mod EXPORTS;
