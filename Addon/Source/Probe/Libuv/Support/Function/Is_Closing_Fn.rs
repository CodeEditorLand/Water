//! # Addon::Probe::Libuv::Support::Function::Is_Closing_Fn: uv_is_closing signature

pub(in crate::Probe::Libuv) type Type =
	unsafe extern "C" fn(*mut c_void) -> c_int;

use std::ffi::{c_int, c_void};
