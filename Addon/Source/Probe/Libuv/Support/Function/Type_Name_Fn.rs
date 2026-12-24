//! # Addon::Probe::Libuv::Support::Function::Type_Name_Fn: uv_handle_type_name signature

use std::ffi::{c_char, c_int};

pub(in crate::Probe::Libuv) type Type = unsafe extern "C" fn(c_int) -> *const c_char;
