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

#[path = "Input/Digests_Of.rs"]
pub mod Digests_Of;

#[path = "Input/Load_Calls.rs"]
pub mod Load_Calls;

#[path = "Input/Policy_Of.rs"]
pub mod Policy_Of;
