//! # Addon::Probe::Libuv::Support::Ffi::Dlsym: dlsym foreign binding

#[cfg(unix)]
unsafe extern "C" {

	/// Resolves `Symbol` in `Handle`.
	pub(in crate::Probe::Libuv) fn dlsym(
		Handle:*mut c_void,

		Symbol:*const c_char,
	) -> *mut c_void;
}

use std::ffi::{c_char, c_void};
