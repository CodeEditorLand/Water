//! # Addon::Array: a JS array of strings
//!
//! ## What this is
//!
//! `napi_create_array_with_length` + `napi_set_element` with `Text` values.
//!
//! ## What it refuses
//!
//! - A napi failure: returned as `Err`.

/// Creates a JS array of strings.
pub unsafe fn Fn(
	env:napi::sys::napi_env,

	Items:&[String],
) -> napi::Result<napi::sys::napi_value> {
	let mut Result:napi::sys::napi_value = std::ptr::null_mut();

	crate::Check::Fn(unsafe {
		napi::sys::napi_create_array_with_length(env, Items.len(), &mut Result)
	})?;

	for (Index, Item) in Items.iter().enumerate() {
		let Value = unsafe { crate::Text::Fn(env, Item)? };

		crate::Check::Fn(unsafe {
			napi::sys::napi_set_element(env, Result, Index as u32, Value)
		})?;
	}

	Ok(Result)
}
