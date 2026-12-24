//! # Addon::Probe::Libuv::Support::Function::Default_Loop_Fn: uv_default_loop signature

pub(in crate::Probe::Libuv) type Type = unsafe extern "C" fn() -> *mut c_void;

use std::ffi::c_void;
