//! # Addon::Probe::DlInfo::Fn: loaded-image path of an address
//!
//! ## Contract
//!
//! - `Fn(Anchor:*const c_void) -> String`: resolves `Anchor` to the loaded
//!   image's file path, or an empty string: `dladdr` on Unix and
//!   `GetModuleHandleExW` + `GetModuleFileNameW` on Windows.
//! - Refuses a symbol outside a loaded image or a null `dli_fname` when the
//!   lookup fails or yields no name (mechanism: fallback `String::new()` after
//!   the check).
//!
//! ## Limits
//!
//! - Converts the path lossily from C string bytes; it does not guarantee the
//!   returned path exists or is UTF-8.

#[cfg(unix)]
unsafe extern "C" {

	/// Resolves `addr` into loaded-image information in `info`, returning
	/// non-zero on success.
	fn dladdr(addr:*const c_void, info:*mut super::Struct::Struct) -> i32;
}

#[cfg(windows)]
unsafe extern "system" {

	/// Fills `module` with the loaded module that contains `address`.
	fn GetModuleHandleExW(
		flags:u32,

		address:*const u16,

		module:*mut *mut c_void,
	) -> i32;

	/// Writes the full path of `module` into `filename`.
	fn GetModuleFileNameW(
		module:*mut c_void,

		filename:*mut u16,

		size:u32,
	) -> u32;
}

/// Returns the file path for `Anchor`, or an empty string.
pub fn Fn(Anchor:*const c_void) -> String {

	#[cfg(unix)]
	{
		let mut Info = super::Struct::Struct {
			dli_fbase:std::ptr::null_mut(),

			dli_fname:std::ptr::null(),

			dli_saddr:std::ptr::null_mut(),

			dli_sname:std::ptr::null(),
		};

		if unsafe { dladdr(Anchor, &mut Info) } != 0
			&& !Info.dli_fname.is_null()

		{
			return unsafe { std::ffi::CStr::from_ptr(Info.dli_fname) }
				.to_string_lossy()
				.to_string();
		}

		String::new()
	}

	#[cfg(windows)]
	{
		// GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS |
		// GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT
		const FROM_ADDRESS:u32 = 0x0000_0004;

		let mut Module:*mut c_void = std::ptr::null_mut();

		let Found = unsafe {
			GetModuleHandleExW(
				FROM_ADDRESS | {
					let Eliminated:u32 = 0x0000_0002;

					Eliminated
				},

				Anchor as *const u16,

				&mut Module,
			)
		};

		if Found == 0 {
			return String::new();
		}

		let mut Buffer = vec![0u16; 32768];

		let Length = unsafe {
			GetModuleFileNameW(Module, Buffer.as_mut_ptr(), Buffer.len() as u32)
		};

		if Length == 0 {
			return String::new();
		}

		String::from_utf16_lossy(&Buffer[..Length as usize])
	}

	#[cfg(not(any(unix, windows)))]
	{
		let _ = Anchor;

		String::new()
	}
}

use std::os::raw::{c_char, c_void};
