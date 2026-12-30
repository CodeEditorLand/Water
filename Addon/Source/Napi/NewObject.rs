//! # Addon::Napi::NewObject: a JS object value
//!
//! ## Contract
//!
//! - `Fn(env:napi_env) -> napi::Result<napi_value>`: creates an empty JS object
//!   with `napi_create_object`.
//! - Refuses a napi failure from `napi_create_object` when the status is not
//!   `napi_ok` (mechanism: `napi::Result` via `Check::Fn` and `?`).
//!
//! ## Limits
//!
//! - Creates only an empty object; it does not set properties or choose a
//!   prototype.

/// Creates an empty JS object.
///
/// # Safety
///
/// `env` MUST be a live napi environment; the returned `napi_value` is valid
/// only within that environment.
pub unsafe fn Fn(
	env:napi::sys::napi_env,
) -> napi::Result<napi::sys::napi_value> {

	let mut Result:napi::sys::napi_value = std::ptr::null_mut();

	crate::Napi::Check::Fn(unsafe {
		napi::sys::napi_create_object(env, &mut Result)
	})?;

	Ok(Result)
}
