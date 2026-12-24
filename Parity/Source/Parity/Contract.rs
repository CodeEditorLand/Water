//! # Parity::Parity::Contract: parity artifact names and comparison labels
//!
//! ## Contract
//!
//! - `Generated::Const`: Reverse artifact directory relative to `WaterDir`.
//! - `Receipt::Const`: receipt file relative to `WaterDir`.
//! - `Replay::Const`: recorded replay file relative to `WaterDir`.
//! - `Reference::Const` and `Candidate::Const`: comparison names recorded in
//!   `Parity.json`.

pub mod Candidate;

pub mod Generated;

pub mod Receipt;

pub mod Reference;

pub mod Replay;
