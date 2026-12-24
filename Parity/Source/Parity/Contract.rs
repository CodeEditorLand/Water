//! # Parity::Parity::Contract: parity artifact names and comparison labels
//!
//! ## Contract
//!
//! - `Generated::Const`: Reverse artifact directory relative to `WaterDir`.
//! - `Receipt::Const`: receipt file relative to `WaterDir`.
//! - `Replay::Const`: recorded replay file relative to `WaterDir`.
//! - `Reference::Const` and `Candidate::Const`: comparison names recorded in
//!   `Parity.json`.

#[path = "Contract/Candidate.rs"]
pub mod Candidate;

#[path = "Contract/Generated.rs"]
pub mod Generated;

#[path = "Contract/Receipt.rs"]
pub mod Receipt;

#[path = "Contract/Reference.rs"]
pub mod Reference;

#[path = "Contract/Replay.rs"]
pub mod Replay;
