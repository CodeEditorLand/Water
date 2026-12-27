//! # Addon::Probe::Libuv::Support::Ffi::Dlopen: dlopen foreign binding

#[cfg(unix)]
unsafe extern "C" {

	/// Opens the main program handle when `Filename` is null.
	pub(in crate::Probe::Libuv) fn dlopen(
		Filename:*const c_char,

		Flags:c_int,
	) -> *mut c_void;
}

use std::ffi::{c_char, c_int, c_void};
