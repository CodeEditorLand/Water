//! # ResearchKeys::Keys::Ledger: ledger readers per source ledger
//!
//! ## Contract
//!
//! - `Protocol::Fn(WaterDir, Rows)`: reads `Protocol.json` shapes, methods and
//!   proxy order.
//! - `Schema::Fn(WaterDir, Rows)`: reads `Schema.json` types, API functions and
//!   provider methods.
//! - `Dictionary::Fn(WaterDir, Rows)`: reads `Dictionary.json` exact surfaces.
//! - `Policy::Fn(WaterDir, Rows)`: reads `Policy.json` surface rows.
//! - `Map::Fn(WaterDir, Rows)`: reads `Map/Mountain.json` exact surface rows.

pub mod Dictionary;

pub mod Map;

pub mod Policy;

pub mod Protocol;

pub mod Schema;
