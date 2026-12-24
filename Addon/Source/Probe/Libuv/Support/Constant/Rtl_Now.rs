//! # Addon::Probe::Libuv::Support::Constant::Rtl_Now: RTLD_NOW value

/// `RTLD_NOW` value shared by macOS and Linux.
#[cfg(unix)]
pub(in crate::Probe::Libuv) const Const:c_int = 2;

#[cfg(unix)]
use std::ffi::c_int;
