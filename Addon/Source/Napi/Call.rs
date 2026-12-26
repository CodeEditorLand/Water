//! # Addon::Napi::Call: call a JS function
//!
//! ## Contract
//!
//! - `Fn(env:napi_env, Receiver:napi_value, Function:napi_value,
//!   Args:&[napi_value]) -> napi::Result<napi_value>`: calls `Function` with
//!   `Receiver` and `Args`, passing a null argv pointer when `Args` is empty.
//! - Refuses a napi failure from `napi_call_function` when the status is not
//!   `napi_ok` (mechanism: `napi::Result` via `Check::Fn` and `?`).
//!
//! ## Limits
//!
//! - Does not coerce or validate `Receiver`, `Function`, or argument handles.

/// Calls `Function` on `Receiver` with `Args`.
///
/// # Safety
///
/// `env` MUST be a live napi environment, and `Receiver`, `Function`, and
/// every handle in `Args` MUST be valid in it.
pub unsafe fn Fn(
	env:napi::sys::napi_env,

	Receiver:napi::sys::napi_value,

	Function:napi::sys::napi_value,

	Args:&[napi::sys::napi_value],
) -> napi::Result<napi::sys::napi_value> {

	let mut Value:napi::sys::napi_value = std::ptr::null_mut();

	crate::Napi::Check::Fn(unsafe {
		napi::sys::napi_call_function(
			env,

			Receiver,

			Function,

			Args.len(),

			if Args.is_empty() { std::ptr::null() } else { Args.as_ptr() },

			&mut Value,
		)
	})?;

	Ok(Value)
}
