//! # Addon::Probe::DlInfo::Struct: Unix `Dl_info` layout
//!
//! ## Contract
//!
//! - `Struct`: Unix `Dl_info` layout filled by `dladdr`.
//!
//! ## Limits
//!
//! - `#[cfg(unix)]` only; a plain C layout record.

/// Unix `Dl_info` layout filled by `dladdr`.
#[cfg(unix)]
#[repr(C)]
pub(super) struct Struct {

	/// Pathname of the shared object containing the address.
	pub(super) dli_fname:*const c_char,

	/// Base address of the shared object.
	pub(super) dli_fbase:*mut c_void,

	/// Name of the symbol nearest the address.
	pub(super) dli_sname:*const c_char,

	/// Address of the nearest symbol.
	pub(super) dli_saddr:*mut c_void,
}

use std::os::raw::{c_char, c_void};
