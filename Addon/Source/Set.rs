//! # Addon::Set: write a named property
//!
//! ## What this is
//!
//! `napi_set_named_property` with a Rust string name.
//!
//! ## What it refuses
//!
//! - A napi failure: returned as `Err`.

/// Sets `Name` on `Object` to `Value`.
pub unsafe fn Fn(
	env:napi::sys::napi_env,

	Object:napi::sys::napi_value,

	Name:&str,

	Value:napi::sys::napi_value,
) -> napi::Result<()> {
	crate::Check::Fn(unsafe {
		napi::sys::napi_set_named_property(
			env,
			Object,
			std::ffi::CString::new(Name)
				.map_err(|Error| napi::Error::from_reason(Error.to_string()))?
				.as_ptr(),
			Value,
		)
	})
}
