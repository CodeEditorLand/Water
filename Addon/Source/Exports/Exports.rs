//! # Addon::Exports::Exports: the `#[module_exports]` hook
//!
//! ## Contract
//!
//! - `Fn(exports:JsObject, env:Env) -> napi::Result<()>`: takes the raw exports
//!   handle and passes `env` and the handle to `Install::Fn`.
//! - Refuses any `Install::Fn` failure when it returns `Err` (mechanism:
//!   returned `napi::Result`).
//!
//! ## Limits
//!
//! - Does not register individual exports; `#[napi]` exports are registered
//!   before this hook runs.
//! - `#[module_exports]` still generates `JsObject` (deprecated in napi 3) and
//!   passes it to `Fn`, so the module allows `deprecated` until the macro hands
//!   `bindgen_prelude::Object` instead.

#![allow(deprecated)]

/// Module registration hook.
#[module_exports]
pub fn Fn(exports:napi::JsObject, env:napi::Env) -> napi::Result<()> {

	let RawExports = unsafe { exports.raw() };

	super::Install::Fn(&env, RawExports)
}

use napi::NapiRaw;

use napi_derive::module_exports;
