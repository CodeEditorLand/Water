//! # Parity::Parity::Replay::Contract: replay basis and surface row
//!
//! ## Contract
//!
//! - `Basis::Const`: basis string recorded in `<WaterDir>/Replay.json`.
//! - `Row::Struct`: one generated `Surfaces.rs` row: provider plus tile and
//!   state metadata.

#[path = "Contract/Basis.rs"]
pub mod Basis;

#[path = "Contract/Row.rs"]
pub mod Row;
