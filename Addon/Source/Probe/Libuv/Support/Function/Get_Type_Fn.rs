//! # Addon::Probe::Libuv::Support::Function::Get_Type_Fn: uv_handle_get_type signature

pub(in crate::Probe::Libuv) type Type =
	unsafe extern "C" fn(*mut c_void) -> c_int;

use std::ffi::{c_int, c_void};
