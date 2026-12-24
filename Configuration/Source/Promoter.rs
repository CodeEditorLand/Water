//! # LibraryWater::Promoter: rules-as-data for mechanical promotion
//!
//! ## Contract
//!
//! - Declares the promoter children: `Rule` (one rule row: `Match`, `Class`,
//!   `Template`, `Parity`), `Load` (`Promoter.json`, base rules or defaults),
//!   and `Classify` (first matching rule for a port, otherwise `semantic`).
//! - Refuses nothing at this level: declaration file; children own their
//!   contracts (mechanism: module boundary).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Promoter::Load`,
//!   `Promoter::Classify`, and `Promoter::Rule` own their contracts.

/// Matches a port against the rules.
#[path = "Promoter/Classify.rs"]
pub mod Classify;

/// Reads `Promoter.json` or falls back to defaults.
#[path = "Promoter/Load.rs"]
pub mod Load;

/// One promoter rule row.
#[path = "Promoter/Rule.rs"]
pub mod Rule;
