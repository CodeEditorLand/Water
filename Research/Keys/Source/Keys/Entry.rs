//! # ResearchKeys::Keys::Entry: generator entry points
//!
//! ## Contract
//!
//! - `Fn::Fn(WaterDir)`: derives the sorted research keys from the existing
//!   Water ledgers.
//! - `Write::Fn(WaterDir, OutDir)`: writes the typed `Keys.rs` fixture into
//!   `OutDir` and returns its report.

pub mod Fn;

pub mod Write;
