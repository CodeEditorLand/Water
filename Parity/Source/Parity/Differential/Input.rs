//! # Parity::Parity::Differential::Input: event, policy and digest inputs
//!
//! ## Contract
//!
//! - `Load_Calls::Fn(Path, Value)`: reads the raw recorded event rows into
//!   deterministic call records.
//! - `Policy_Of::Fn(WaterDir)`: reads policy strategy/effect counts when
//!   `Policy.json` is present.
//! - `Digests_Of::Fn(WaterDir, Events, Cases)`: SHA-256 digests of the present
//!   differential inputs and canonical cases.

pub mod Digests_Of;

pub mod Load_Calls;

pub mod Policy_Of;
