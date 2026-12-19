//! # Addon::Property: read a named property
//!
//! ## What this is
//!
//! `napi_get_named_property` with a Rust string name.
//!
//! ## What it refuses
//!
//! - A napi failure: returned as `Err`.

/// Reads `Name` from `Object`.
pub unsafe fn Fn(
	env:napi::sys::napi_env,

	Object:napi::sys::napi_value,

	Name:&str,
) -> napi::Result<napi::sys::napi_value> {
	let CName = std::ffi::CString::new(Name)
		.map_err(|Error| napi::Error::from_reason(Error.to_string()))?;

	let mut Value:napi::sys::napi_value = std::ptr::null_mut();

	crate::Check::Fn(unsafe {
		napi::sys::napi_get_named_property(
			env,
			Object,
			CName.as_ptr(),
			&mut Value,
		)
	})?;

	Ok(Value)
}
