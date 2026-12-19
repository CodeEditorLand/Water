//! # Addon::Arm: the `arm` / `armed` napi exports
//!
//! ## What this is
//!
//! Toggles the probe switch (`Events::Armed`): `arm(true)` starts recording,
//! `arm(false)` returns to silent; `armed()` reads it. Hooks stay installed
//! either way.
//!
//! ## What it refuses
//!
//! - Nothing: a plain flag.

use napi_derive::napi;

/// Sets the probe switch.
#[napi(js_name = "arm")]
pub fn Fn(Enabled:bool) -> napi::Result<()> {
	Events::Armed::Set(Enabled);

	Ok(())
}

/// Reads the probe switch.
#[napi(js_name = "armed")]
pub fn Read() -> napi::Result<bool> {
	Ok(Events::Armed::Get())
}
