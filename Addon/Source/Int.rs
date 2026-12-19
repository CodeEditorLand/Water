//! # Addon::Int: a JS integer value
//!
//! ## What this is
//!
//! `napi_create_int32` from a Rust `i32`.
//!
//! ## What it refuses
//!
//! - A napi failure: returned as `Err`.

/// Creates a JS number from `Value`.
pub unsafe fn Fn(
	env:napi::sys::napi_env,

	Value:i32,
) -> napi::Result<napi::sys::napi_value> {
	let mut Result:napi::sys::napi_value = std::ptr::null_mut();

	crate::Check::Fn(unsafe {
		napi::sys::napi_create_int32(env, Value, &mut Result)
	})?;

	Ok(Result)
}
