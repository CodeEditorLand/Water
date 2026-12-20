//! # Addon::Native: the C-ABI native hook sink
//!
//! ## Contract
//!
//! - `Record(Port, Args, Result, Error) -> Result<(), String>`: when
//!   `Events::Armed` is true, pushes a `Events::Row::Struct` with zero
//!   duration, the process id, the `WATER_FLOW` (default `flow`) and an empty
//!   stack into the in-memory ring, forwards it to the live socket best-effort,
//!   and appends it to the open durable store.
//! - `WaterNativeRecord(Port, Args, Result, Error)`: `extern "C"` entry point
//!   for a patched Node C++ hook; reads C strings (null becomes empty), ignores
//!   every failure and never unwinds across the FFI boundary.
//! - `MUST` return `Ok(())` without recording when `Events::Armed` is false.
//! - Refuses a failed ring push or durable append by propagating the error
//!   string (mechanism: `Result` via `?`).
//!
//! ## Limits
//!
//! - `Record` does not bound the text; callers pass already bounded path or
//!   descriptor strings.
//! - `WaterNativeRecord` drops errors and has no JS stack, so native rows carry
//!   an empty stack.
//! - A durable append failure is reported after the row was already pushed to
//!   the ring and sent live; the call does not roll those back.

use std::ffi::c_char;

/// Reads a nullable C string into an owned `String` (null becomes empty).
///
/// # Safety
///
/// `Ptr` MUST be null or point to a NUL-terminated C string valid for the
/// duration of the call.
pub unsafe fn Read(Ptr:*const c_char) -> String {

	if Ptr.is_null() {
		return String::new();
	}

	unsafe { std::ffi::CStr::from_ptr(Ptr) }.to_string_lossy().to_string()
}

/// Flow id from `WATER_FLOW`, defaulting to `flow`.
fn Flow() -> String {

	std::env::var("WATER_FLOW").unwrap_or_else(|_| "flow".to_string())
}

/// Records one native operation row into the ring, live socket, and durable
/// store when armed.
pub fn Record(
	Port:&str,

	Args:&str,

	Result:&str,

	Error:bool,
) -> Result<(), String> {

	if !Events::Armed::Get() {
		return Ok(());
	}

	let Row = Events::Row::Struct {
		Args:Args.to_string(),

		ArgsBytes:Args.len() as u64,

		DurationMS:0,

		Error,

		Flow:Flow(),

		PID:std::process::id() as u64,

		Port:Port.to_string(),

		Result:Result.to_string(),

		ResultBytes:Result.len() as u64,

		Stack:Vec::new(),
	};

	Events::Push::Fn(Row.clone())?;

	Events::Live::Send(&Row);

	crate::Ledger::Record(Row)
}

/// C-ABI hook called by the optional Node C++ patch; failures are swallowed.
///
/// # Safety
///
/// Every pointer MUST be null or a valid NUL-terminated C string.
#[unsafe(no_mangle)]
pub extern "C" fn WaterNativeRecord(
	Port:*const c_char,

	Args:*const c_char,

	Result:*const c_char,

	Error:bool,
) {

	let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
		let Port = unsafe { Read(Port) };

		let Args = unsafe { Read(Args) };

		let Result = unsafe { Read(Result) };

		let _ = Record(&Port, &Args, &Result, Error);
	}));
}

#[cfg(test)]
mod Tests {
	use std::ffi::CString;

	/// Null and valid C strings both decode without panicking.
	#[test]
	fn Read_Handles_Null_And_CString() {
		assert_eq!(unsafe { super::Read(std::ptr::null()) }, "");

		let Text = CString::new("Libuv/fs/open").unwrap();

		assert_eq!(unsafe { super::Read(Text.as_ptr()) }, "Libuv/fs/open");
	}

	/// The C-ABI entry accepts null pointers and an unarmed flag without
	/// panicking.
	#[test]
	fn C_Abi_Is_Safe_When_Unarmed_And_Null() {
		Events::Armed::Set(false);

		super::WaterNativeRecord(
			std::ptr::null(),

			std::ptr::null(),

			std::ptr::null(),

			false,
		);
	}
}
