//! # Addon::Probe::Arm::Read: the `armed` napi export
//!
//! ## Contract
//!
//! - `Fn() -> napi::Result<bool>`: returns the current `Events::Ring::Armed`
//!   value and returns `Ok`.
//!
//! ## Limits
//!
//! - Reads only the flag.

/// Reads the probe switch.
#[napi(js_name = "armed")]
pub fn Fn() -> napi::Result<bool> { Ok(Events::Ring::Armed::Get::Fn()) }

use napi_derive::napi;
