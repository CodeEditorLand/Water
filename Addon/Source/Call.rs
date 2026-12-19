//! # Addon::Call: call a JS function
//!
//! ## What this is
//!
//! `napi_call_function` with a receiver and raw arguments.
//!
//! ## What it refuses
//!
//! - A napi failure: returned as `Err`.

/// Calls `Function` on `Receiver` with `Args`.
pub unsafe fn Fn(
	env:napi::sys::napi_env,

	Receiver:napi::sys::napi_value,

	Function:napi::sys::napi_value,

	Args:&[napi::sys::napi_value],
) -> napi::Result<napi::sys::napi_value> {
	let mut Value:napi::sys::napi_value = std::ptr::null_mut();

	crate::Check::Fn(unsafe {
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
