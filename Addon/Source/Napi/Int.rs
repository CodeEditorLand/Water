//! # Addon::Napi::Int: a JS integer value
//!
//! ## Contract
//!
//! - `Fn(env:napi_env, Value:i32) -> napi::Result<napi_value>`: creates a JS
//!   number from `Value` with `napi_create_int32`.
//! - Refuses a napi failure from `napi_create_int32` when the status is not
//!   `napi_ok` (mechanism: `napi::Result` via `Check::Fn` and `?`).
//!
//! ## Limits
//!
//! - Handles only `i32`; it does not create other numeric widths.

/// Creates a JS number from `Value`.
///
/// # Safety
///
/// `env` MUST be a live napi environment; the returned `napi_value` is valid
/// only within that environment.
pub unsafe fn Fn(
	env:napi::sys::napi_env,

	Value:i32,
) -> napi::Result<napi::sys::napi_value> {

	let mut Result:napi::sys::napi_value = std::ptr::null_mut();

	crate::Napi::Check::Fn(unsafe {
		napi::sys::napi_create_int32(env, Value, &mut Result)
	})?;

	Ok(Result)
}
