//! # Addon::DlInfo: dladdr wrapper
//!
//! ## What this is
//!
//! Resolves the file path of a symbol inside this addon (`dladdr`), so children
//! can `--require probe.node` and parameters carry `ProbePath`.
//!
//! ## What it refuses
//!
//! - A symbol not in a loaded image: empty string.

use std::os::raw::{c_char, c_void};

#[repr(C)]
struct Struct {
	dli_fname:*const c_char,

	dli_fbase:*mut c_void,

	dli_sname:*const c_char,

	dli_saddr:*mut c_void,
}

unsafe extern "C" {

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
