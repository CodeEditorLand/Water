//! # Addon::Probe::Libuv::Support::Function::Walk_Fn: uv_walk signature

pub(in crate::Probe::Libuv) type Type = unsafe extern "C" fn(
	*mut c_void,
	Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,

	*mut c_void,
) -> c_int;

use std::ffi::{c_int, c_void};
