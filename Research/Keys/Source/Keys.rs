//! # ResearchKeys::Keys: deterministic research Keys fixture generator
//!
//! ## Contract
//!
//! - `Entry::Fn::Fn(<WaterDir>) -> Result<Vec<Row>, String>`: reads the existing
//!   Water ledgers `Protocol.json` (`shapeNames`, `shapeMethods`,
//!   `shapeSignatures`, `proxyOrder`), `Schema.json` (`types`, `api`, `methods`),
//!   `Dictionary.json` (`surfaces`), `Policy.json` (`surfaces`) and
//!   `Map/Mountain.json` (`files`), derives one sorted `Row` per source key and
//!   refuses missing or malformed ledgers.
//! - `Entry::Write::Fn(<WaterDir>, <OutDir>) -> Result<Report, String>`: writes
//!   sorted `Keys.json` and `Keys.rs` rows under `<OutDir>` and returns total,
//!   kind and source counts plus the SHA-256 of `Keys.json`.
//! - `MUST` sort rows deterministically through a `BTreeSet<Row>` and never
//!   read VS Code TypeScript directly (ledgers only).
//! - `MUST NOT` write product rows or touch product `Generated`, `Override` or
//!   `Source`.
//!
//! ## Limits
//!
//! - Keys are source candidates for the research driver only; no row carries
//!   observation evidence or product truth.
//! - The ledgers currently carry no proposed-API markers, so `Proposed` stays
//!   `false` until a ledger marks a key.

pub mod Contract;

pub mod Entry;

pub mod Ledger;

pub mod Render;

pub mod Row;
