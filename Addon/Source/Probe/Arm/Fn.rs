//! # Addon::Probe::Arm::Fn: the `arm` napi export
//!
//! ## Contract
//!
//! - `Fn(Enabled:bool) -> napi::Result<()>`: sets `Events::Ring::Armed` to
//!   `Enabled` and returns `Ok`.
//!
//! ## Limits
//!
//! - Toggles only the flag; it does not install or remove hooks.

/// Sets the probe switch.
#[napi(js_name = "arm")]
pub fn Fn(Enabled:bool) -> napi::Result<()> {

	Events::Ring::Armed::Set::Fn(Enabled);

	Ok(())
}

use napi_derive::napi;
