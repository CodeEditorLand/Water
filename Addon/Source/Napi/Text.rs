//! # Addon::Napi::Text: a JS string value
//!
//! ## Contract
//!
//! - `Fn(env:napi_env, Value:&str) -> napi::Result<napi_value>`: creates a
//!   UTF-8 JS string from `Value` with `napi_create_string_utf8`.
//! - Refuses a napi failure from `napi_create_string_utf8` when the status is
//!   not `napi_ok` (mechanism: `napi::Result` via `Check::Fn` and `?`).
//!
//! ## Limits
//!
//! - Accepts only Rust `&str` (valid UTF-8); it does not transcode arbitrary
//!   byte buffers.

/// Creates a JS string from `Value`.
///
/// # Safety
///
/// `env` MUST be a live napi environment; the returned `napi_value` is valid
/// only within that environment.
pub unsafe fn Fn(
	env:napi::sys::napi_env,

	Value:&str,
) -> napi::Result<napi::sys::napi_value> {

	let mut Result:napi::sys::napi_value = std::ptr::null_mut();

	crate::Napi::Check::Fn(unsafe {
		napi::sys::napi_create_string_utf8(
			env,

			Value.as_ptr() as *const std::os::raw::c_char,

			Value.len() as isize,

			&mut Result,
		)
	})?;

	Ok(Result)
}
