//! # Addon::Probe::Libuv::Support::Function::Loop_Alive_Fn: uv_loop_alive signature

pub(in crate::Probe::Libuv) type Type =
	unsafe extern "C" fn(*mut c_void) -> c_int;

use std::ffi::{c_int, c_void};
