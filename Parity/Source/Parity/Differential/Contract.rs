//! # Parity::Parity::Differential::Contract: differential inputs and constants
//!
//! ## Contract
//!
//! - `Seeds::Const`: fixed deterministic fuzz seeds.
//! - `Sample::Const`: maximum recorded calls sampled per seed.
//! - `Call::Struct`: one recorded call reduced for differential replay.
//! - `Diff_Key::Type`: one differential diff entry keyed without its seed.

#[path = "Contract/Call.rs"]
pub mod Call;

#[path = "Contract/Diff_Key.rs"]
pub mod Diff_Key;

#[path = "Contract/Sample.rs"]
pub mod Sample;

#[path = "Contract/Seeds.rs"]
pub mod Seeds;
