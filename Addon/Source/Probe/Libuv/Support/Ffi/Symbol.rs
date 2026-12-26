//! # Addon::Probe::Libuv::Support::Ffi::Symbol: one dlsym lookup as a typed pointer

/// Resolves one symbol from `Handle` as a `T` function pointer.
#[cfg(unix)]
pub(in crate::Probe::Libuv) unsafe fn Fn<T>(
	Handle:*mut c_void,

	Name:&str,
) -> Option<T> {

	let Name = CString::new(Name).ok()?;

	let Pointer = unsafe { Dlsym::dlsym(Handle, Name.as_ptr()) };

	if Pointer.is_null() {
		return None;
	}

	Some(unsafe { std::mem::transmute_copy::<*mut c_void, T>(&Pointer) })
}

use std::ffi::{CString, c_void};

#[cfg(unix)]
use super::Dlsym;
