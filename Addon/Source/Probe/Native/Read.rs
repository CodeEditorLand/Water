//! # Addon::Probe::Native::Read: nullable C string to String
//!
//! ## Contract
//!
//! - `Fn(Ptr:*const c_char) -> String`: reads a nullable C string into an owned
//!   `String` (null becomes empty).
//!
//! ## Limits
//!
//! - Lossy UTF-8 conversion; the pointer must be NUL-terminated when non-null.

/// Reads a nullable C string into an owned `String` (null becomes empty).
///
/// # Safety
///
/// `Ptr` MUST be null or point to a NUL-terminated C string valid for the
/// duration of the call.
pub unsafe fn Fn(Ptr:*const c_char) -> String {

	if Ptr.is_null() {
		return String::new();
	}

	unsafe { std::ffi::CStr::from_ptr(Ptr) }.to_string_lossy().to_string()
}

use std::ffi::c_char;
