//! # Addon::Arm: the `arm` / `armed` napi exports
//!
//! ## Contract
//!
//! - `Fn(Enabled:bool) -> napi::Result<()>`: sets `Events::Armed` to `Enabled`.
//! - `Read() -> napi::Result<bool>`: returns the current `Events::Armed` value.
//! - `MUST` return `Ok` unconditionally; neither export can fail.
//!
//! ## Limits
//!
//! - Toggles only the `Events::Armed` flag; it does not install or remove
//!   hooks.

use napi_derive::napi;

/// Sets the probe switch.
#[napi(js_name = "arm")]
pub fn Fn(Enabled:bool) -> napi::Result<()> {

	Events::Armed::Set(Enabled);

	Ok(())
}

/// Reads the probe switch.
#[napi(js_name = "armed")]
pub fn Read() -> napi::Result<bool> { Ok(Events::Armed::Get()) }
