//! # Addon::DlInfo: dladdr wrapper
//!
//! ## Contract
//!
//! - `Fn(Anchor:*const c_void) -> String`: resolves `Anchor` with `dladdr` and
//!   returns the loaded image's file path, or an empty string.
//! - Refuses a symbol outside a loaded image or a null `dli_fname` when
//!   `dladdr` returns zero or no name (mechanism: fallback `String::new()`
//!   after the `if` check).
//!
//! ## Limits
//!
//! - Converts the path lossily from C string bytes; it does not guarantee the
//!   returned path exists or is UTF-8.

use std::os::raw::{c_char, c_void};

/// C `Dl_info` layout filled by `dladdr`.
#[repr(C)]
struct Struct {

	/// Pathname of the shared object containing the address.
	dli_fname:*const c_char,

	/// Base address of the shared object.
	dli_fbase:*mut c_void,

	/// Name of the symbol nearest the address.
	dli_sname:*const c_char,

	/// Address of the nearest symbol.
	dli_saddr:*mut c_void,
}

unsafe extern "C" {

	/// Resolves `addr` into loaded-image information in `info`, returning
	/// non-zero on success.
	fn dladdr(addr:*const c_void, info:*mut Struct) -> i32;
}

/// Returns the file path for `Anchor`, or an empty string.
pub fn Fn(Anchor:*const c_void) -> String {

	let mut Info = Struct {
		dli_fbase:std::ptr::null_mut(),

		dli_fname:std::ptr::null(),

		dli_saddr:std::ptr::null_mut(),

		dli_sname:std::ptr::null(),
	};

	if unsafe { dladdr(Anchor, &mut Info) } != 0 && !Info.dli_fname.is_null() {
		return unsafe { std::ffi::CStr::from_ptr(Info.dli_fname) }
			.to_string_lossy()
			.to_string();
	}

	String::new()
}
