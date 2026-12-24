//! # Addon::Probe::Libuv::Support::Constant: FFI constants
//!
//! ## Contract
//!
//! - Declares `Max_Handles` (snapshot handle bound) and `Rtl_Now`
//!   (`RTLD_NOW` value on Unix).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its constant.

pub(in crate::Probe::Libuv) mod Max_Handles;

pub(in crate::Probe::Libuv) mod Rtl_Now;
