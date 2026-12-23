//! # Water::Export: Water's custom export dialect
//!
//! ## Contract
//!
//! - `DIALECT`: `water.parity@0.1|surface,route,ledger`, the dialect Water owns
//!   for its parity surfaces, routes and ledgers.
//! - `EXPORTS`: the payload contracts for `surface`, `route` and `ledger`, in
//!   the Exchange `operation|inputs|outputs|requires|provides` grammar.
//! - `MUST` keep the value parseable by `Composite::Dialect::Parse`.
//!
//! ## Limits
//!
//! - Declaration only: Exchange scans these constants from source; they are
//!   not a runtime registry.

/// Water's custom export dialect.
pub const DIALECT:&str = "water.parity@0.1|surface,route,ledger";

/// Water's custom export payloads.
pub const EXPORTS:&str = "surface|water.surface|water.surface|filesystem|water-surface;route|water.route|water.route|filesystem|water-route;ledger|water.ledger|water.ledger|filesystem|water-ledger";
