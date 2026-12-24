//! # Addon::Probe::Libuv::Support::Function::Loop_Now_Fn: uv_now signature

use std::ffi::c_void;

pub(in crate::Probe::Libuv) type Type = unsafe extern "C" fn(*mut c_void) -> u64;
