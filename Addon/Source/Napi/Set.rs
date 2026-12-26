//! # Addon::Napi::Set: write a named property
//!
//! ## Contract
//!
//! - `Fn(env:napi_env, Object:napi_value, Name:&str, Value:napi_value) ->
//!   napi::Result<()>`: sets `Name` on `Object` to `Value` with
//!   `napi_set_named_property`.
//! - Refuses a `Name` containing an interior NUL byte (mechanism:
//!   `CString::new` `Err` mapped to `napi::Error`).
//! - Refuses a napi failure from `napi_set_named_property` when the status is
//!   not `napi_ok` (mechanism: `napi::Result` via `Check::Fn`).
//!
//! ## Limits
//!
//! - Does not validate `Object` or `Value`, or whether the write is visible to
//!   other handles.

/// Sets `Name` on `Object` to `Value`.
///
/// # Safety
///
/// `env` MUST be a live napi environment and `Object` and `Value` MUST be
/// valid handles in it.
pub unsafe fn Fn(
	env:napi::sys::napi_env,

	Object:napi::sys::napi_value,

	Name:&str,

	Value:napi::sys::napi_value,
) -> napi::Result<()> {

	crate::Napi::Check::Fn(unsafe {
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
