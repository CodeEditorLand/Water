//! # Parity::Parity::Differential::Contract: differential inputs and constants
//!
//! ## Contract
//!
//! - `Seeds::Const`: fixed deterministic fuzz seeds.
//! - `Sample::Const`: maximum recorded calls sampled per seed.
//! - `Call::Struct`: one recorded call reduced for differential replay.
//! - `Diff_Key::Type`: one differential diff entry keyed without its seed.

pub mod Call;

pub mod Diff_Key;

pub mod Sample;

pub mod Seeds;
