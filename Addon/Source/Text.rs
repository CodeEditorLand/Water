//! # Addon::Text: a JS string value
//!
//! ## What this is
//!
//! `napi_create_string_utf8` from a Rust `&str`.
//!
//! ## What it refuses
//!
//! - A napi failure: returned as `Err`.

/// Creates a JS string from `Value`.
pub unsafe fn Fn(
	env:napi::sys::napi_env,

	Value:&str,
) -> napi::Result<napi::sys::napi_value> {
	let mut Result:napi::sys::napi_value = std::ptr::null_mut();

	crate::Check::Fn(unsafe {
		napi::sys::napi_create_string_utf8(
			env,
			Value.as_ptr() as *const std::os::raw::c_char,
			Value.len() as isize,
			&mut Result,
		)
	})?;

	Ok(Result)
}
