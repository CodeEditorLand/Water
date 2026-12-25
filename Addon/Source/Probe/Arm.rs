//! # Addon::Probe::Arm: the `arm` / `armed` napi exports
//!
//! ## Contract
//!
//! - `Fn::Fn(Enabled:bool) -> napi::Result<()>`: sets `Events::Ring::Armed` to
//!   `Enabled`.
//! - `Read::Fn() -> napi::Result<bool>`: returns the current
//!   `Events::Ring::Armed` value.
//! - `MUST` return `Ok` unconditionally; neither export can fail.
//!
//! ## Limits
//!
//! - Toggles only the `Events::Ring::Armed` flag; it does not install or remove
//!   hooks.

pub mod Fn;

pub mod Read;
