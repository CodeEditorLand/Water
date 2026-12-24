//! # ResearchKeys::Keys::Entry: generator entry points
//!
//! ## Contract
//!
//! - `Fn::Fn(WaterDir)`: derives the sorted research keys from the existing
//!   Water ledgers.
//! - `Write::Fn(WaterDir, OutDir)`: writes `Keys.json` and `Keys.rs` into
//!   `OutDir` and returns their report.

pub mod Fn;

pub mod Write;
