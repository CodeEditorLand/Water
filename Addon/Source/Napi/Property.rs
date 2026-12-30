//! # Addon::Napi::Property: read a named property
//!
//! ## Contract
//!
//! - `Fn(env:napi_env, Object:napi_value, Name:&str) ->
//!   napi::Result<napi_value>`: reads the named property `Name` from `Object`
//!   with `napi_get_named_property`.
//! - Refuses a `Name` containing an interior NUL byte (mechanism:
//!   `CString::new` `Err` mapped to `napi::Error`).
//! - Refuses a napi failure from `napi_get_named_property` when the status is
//!   not `napi_ok` (mechanism: `napi::Result` via `Check::Fn` and `?`).
//!
//! ## Limits
//!
//! - Does not inspect or validate the returned JS value.

/// Reads `Name` from `Object`.
///
/// # Safety
///
/// `env` MUST be a live napi environment and `Object` MUST be a valid handle
/// in it.
pub unsafe fn Fn(
	env:napi::sys::napi_env,

	Object:napi::sys::napi_value,

	Name:&str,
) -> napi::Result<napi::sys::napi_value> {

	let CName = std::ffi::CString::new(Name)
		.map_err(|Error| napi::Error::from_reason(Error.to_string()))?;

	let mut Value:napi::sys::napi_value = std::ptr::null_mut();

	crate::Napi::Check::Fn(unsafe {
		napi::sys::napi_get_named_property(
			env,

			Object,

			CName.as_ptr(),

			&mut Value,
		)
	})?;

	Ok(Value)
}
