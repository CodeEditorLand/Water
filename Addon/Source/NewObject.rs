//! # Addon::NewObject: a JS object value
//!
//! ## What this is
//!
//! `napi_create_object`.
//!
//! ## What it refuses
//!
//! - A napi failure: returned as `Err`.

/// Creates an empty JS object.
pub unsafe fn Fn(
	env:napi::sys::napi_env,
) -> napi::Result<napi::sys::napi_value> {
	let mut Result:napi::sys::napi_value = std::ptr::null_mut();

	crate::Check::Fn(unsafe {
		napi::sys::napi_create_object(env, &mut Result)
	})?;

	Ok(Result)
}
