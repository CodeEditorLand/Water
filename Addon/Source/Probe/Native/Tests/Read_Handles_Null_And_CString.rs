//! # Addon::Probe::Native::Tests::Read_Handles_Null_And_CString: null and valid C strings both decode without panicking

/// Null and valid C strings both decode without panicking.
#[test]
fn Fn() {

	assert_eq!(unsafe { super::super::Read::Fn(std::ptr::null()) }, "");

	assert_eq!(
		unsafe {
			super::super::Read::Fn(
				CString::new("Libuv/fs/open").unwrap().as_ptr(),
			)
		},

		"Libuv/fs/open"
	);
}

use std::ffi::CString;
