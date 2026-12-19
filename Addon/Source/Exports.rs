//! # Addon::Exports: the `#[module_exports]` hook
//!
//! ## What this is
//!
//! Runs when the addon loads (after `#[napi]` exports are registered): passes
//! the exports object and the env to `Install`.
//!
//! ## What it refuses
//!
//! - Any `Install` failure: propagated as a napi error.

use napi::NapiRaw;
use napi_derive::module_exports;

/// Module registration hook.
#[module_exports]
pub fn Fn(exports:napi::JsObject, env:napi::Env) -> napi::Result<()> {
	let RawExports = unsafe { exports.raw() };

	crate::Install::Fn(&env, RawExports)
}
