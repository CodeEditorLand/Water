//! # Addon::Probe::Libuv::Support::Function::Loop_Now_Fn: uv_now signature

pub(in crate::Probe::Libuv) type Type =
	unsafe extern "C" fn(*mut c_void) -> u64;

use std::ffi::c_void;
