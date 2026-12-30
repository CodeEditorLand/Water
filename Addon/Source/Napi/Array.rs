//! # Addon::Napi::Array: a JS array of strings
//!
//! ## Contract
//!
//! - `Fn(env:napi_env, Items:&[String]) -> napi::Result<napi_value>`: creates a
//!   JS array of `Items.len()` elements and fills each with a JS string from
//!   `Items`.
//! - Refuses a napi failure from array creation, string creation, or element
//!   assignment when the status is not `napi_ok` (mechanism: `napi::Result` via
//!   `Check::Fn` and `?`).
//!
//! ## Limits
//!
//! - Does not roll back a partially filled array when a later element fails.
//! - Does not validate `env` or the lifetime of the returned handle.

/// Creates a JS array of strings.
///
/// # Safety
///
/// `env` MUST be a live napi environment; the returned `napi_value` is valid
/// only within that environment.
pub unsafe fn Fn(
	env:napi::sys::napi_env,

	Items:&[String],
) -> napi::Result<napi::sys::napi_value> {

	let mut Result:napi::sys::napi_value = std::ptr::null_mut();

	crate::Napi::Check::Fn(unsafe {
		napi::sys::napi_create_array_with_length(env, Items.len(), &mut Result)
	})?;

	for (Index, Item) in Items.iter().enumerate() {
		let Value = unsafe { crate::Napi::Text::Fn(env, Item)? };

		crate::Napi::Check::Fn(unsafe {
			napi::sys::napi_set_element(env, Result, Index as u32, Value)
		})?;
	}

	Ok(Result)
}
