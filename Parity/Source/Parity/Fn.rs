//! # Parity::Parity::Fn: the parity pass entry and its input loaders
//!
//! ## Contract
//!
//! - `Fn::Fn(WaterDir) -> Result<Value, String>`: runs the parity pass,
//!   writes `<WaterDir>/Parity.json`, `<WaterDir>/Replay.json` and the
//!   receipt, and returns the written parity JSON value.
//! - `Load_Stubs::Fn(WaterDir, Model, Allowed)`: reads and validates the
//!   Reverse stubs.
//! - `Normalize_Event_Port::Fn(Port, Schema, Dictionary, Shape_Of,
//!   Proxy_Order)`: normalizes one observed port schema-first with the
//!   Coverage canonical-port fallback.
//! - `Load_Events::Fn(Path, Shape_Of, Proxy_Order, Schema, Dictionary)`:
//!   normalizes every event row's `Port` and groups call records by surface.
//! - `Merge::Fn(Target, Fields)`: merges top-level object fields.
//! - `Digests_Of::Fn(WaterDir, Events)`: digests of the present inputs.

#[path = "Fn/Digests_Of.rs"]
pub mod Digests_Of;

#[path = "Fn/Fn.rs"]
pub mod Fn;

#[path = "Fn/Load_Events.rs"]
pub mod Load_Events;

#[path = "Fn/Load_Stubs.rs"]
pub mod Load_Stubs;

#[path = "Fn/Merge.rs"]
pub mod Merge;

#[path = "Fn/Normalize_Event_Port.rs"]
pub mod Normalize_Event_Port;
