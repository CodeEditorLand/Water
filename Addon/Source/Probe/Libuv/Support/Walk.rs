//! # Addon::Probe::Libuv::Support::Walk: bounded uv_walk callback

/// `uv_walk` callback: appends one handle type name, bounded by
/// `Max_Handles::Const`.
pub(in crate::Probe::Libuv) unsafe extern "C" fn Fn(
	Handle:*mut c_void,
	Arg:*mut c_void,
) {
	if Handle.is_null() || Arg.is_null() {
		return;
	}

	let State = unsafe { &mut *(Arg as *mut WalkState) };

	if State.Handles.len() >= Max_Handles::Const {
		return;
	}

	let Type = unsafe { (State.Symbols.GetType)(Handle) };

	let Name = unsafe { (State.Symbols.TypeName)(Type) };

	let Text = if Name.is_null() {
		"unknown".to_string()
	} else {
		unsafe { CStr::from_ptr(Name) }.to_string_lossy().to_string()
	};

	let Closing = unsafe { (State.Symbols.IsClosing)(Handle) } != 0;

	State.Handles.push(if Closing {
		format!("{}:closing", Text)
	} else {
		Text
	});
}

use std::ffi::{CStr, c_void};

use super::Constant::Max_Handles;
use super::Record::Walk_State::Struct as WalkState;
