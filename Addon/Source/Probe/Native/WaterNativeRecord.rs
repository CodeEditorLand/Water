//! # Addon::Probe::Native::WaterNativeRecord: C-ABI native hook entry
//!
//! ## Contract
//!
//! - `Fn(Port, Args, Result, Error)`: `extern "C"` entry point for a patched
//!   Node C++ hook; reads C strings (null becomes empty), ignores every failure
//!   and never unwinds across the FFI boundary.
//!
//! ## Limits
//!
//! - Drops errors and has no JS stack, so native rows carry an empty stack.

/// C-ABI hook called by the optional Node C++ patch; failures are swallowed.
///
/// # Safety
///
/// Every pointer MUST be null or a valid NUL-terminated C string.
#[unsafe(no_mangle)]
pub extern "C" fn Fn(
	Port:*const c_char,

	Args:*const c_char,

	Result:*const c_char,

	Error:bool,
) {

	let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
		let Port = unsafe { super::Read::Fn(Port) };

		let Args = unsafe { super::Read::Fn(Args) };

		let Result = unsafe { super::Read::Fn(Result) };

		let _ = super::Record::Fn(&Port, &Args, &Result, Error);
	}));
}

use std::ffi::c_char;
