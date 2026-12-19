//! # Addon: the probe as a napi-rs addon (`probe.node`)
//!
//! ## What this is
//!
//! A napi-rs addon crate (`napi_build::setup()` in `build.rs`, module
//! registration by the `napi` crate, `#[module_exports]` from `napi-derive`).
//! On load it resolves its own path via `dladdr`, exposes it as
//! `__WATER_PROBE_PATH__` so children can `--require probe.node`, and runs the
//! compiled probe bootstrap (`Water::Probe::Bootstrap`) in the host context
//! via `process.getBuiltinModule('vm').runInThisContext`.
//!
//! ## What it refuses
//!
//! - A host without `process.getBuiltinModule` or `vm.runInThisContext`: the
//!   install returns a napi error and the addon refuses to load.

use napi::{Env, JsObject, Result};
use napi_derive::{module_exports, napi};
use std::os::raw::{c_char, c_void};

#[repr(C)]
struct DlInfo {
	dli_fname:*const c_char,
	dli_fbase:*mut c_void,
	dli_sname:*const c_char,
	dli_saddr:*mut c_void,
}

unsafe extern "C" {
	fn dladdr(addr:*const c_void, info:*mut DlInfo) -> i32;
}

fn Check(Status:napi::sys::napi_status) -> Result<()> {
	if Status == napi::sys::Status::napi_ok {
		Ok(())
	} else {
		Err(napi::Error::from_reason(format!("napi status {}", Status)))
	}
}

unsafe fn Property(env:napi::sys::napi_env, Object:napi::sys::napi_value, Name:&str) -> Result<napi::sys::napi_value> {
	let CName = std::ffi::CString::new(Name).map_err(|Error| napi::Error::from_reason(Error.to_string()))?;
	let mut Value:napi::sys::napi_value = std::ptr::null_mut();

	Check(unsafe { napi::sys::napi_get_named_property(env, Object, CName.as_ptr(), &mut Value) })?;

	Ok(Value)
}

unsafe fn Set(env:napi::sys::napi_env, Object:napi::sys::napi_value, Name:&str, Value:napi::sys::napi_value) -> Result<()> {
	let CName = std::ffi::CString::new(Name).map_err(|Error| napi::Error::from_reason(Error.to_string()))?;

	Check(unsafe { napi::sys::napi_set_named_property(env, Object, CName.as_ptr(), Value) })
}

unsafe fn Call(env:napi::sys::napi_env, Receiver:napi::sys::napi_value, Function:napi::sys::napi_value, Args:&[napi::sys::napi_value]) -> Result<napi::sys::napi_value> {
	let mut Value:napi::sys::napi_value = std::ptr::null_mut();
	let Pointer = if Args.is_empty() { std::ptr::null() } else { Args.as_ptr() };

	Check(unsafe { napi::sys::napi_call_function(env, Receiver, Function, Args.len(), Pointer, &mut Value) })?;

	Ok(Value)
}

unsafe fn Text(env:napi::sys::napi_env, Value:&str) -> Result<napi::sys::napi_value> {
	let mut Result:napi::sys::napi_value = std::ptr::null_mut();

	Check(unsafe { napi::sys::napi_create_string_utf8(env, Value.as_ptr() as *const c_char, Value.len(), &mut Result) })?;

	Ok(Result)
}

/// Runs the probe bootstrap in the host context.
fn Install(env:&Env) -> Result<()> {
	let Raw = env.raw();
	let mut Global:napi::sys::napi_value = std::ptr::null_mut();

	Check(unsafe { napi::sys::napi_get_global(Raw, &mut Global) })?;

	// Resolve this addon's path via dladdr so children can `--require probe.node`.
	let mut Info = DlInfo { dli_fname:std::ptr::null(), dli_fbase:std::ptr::null_mut(), dli_sname:std::ptr::null(), dli_saddr:std::ptr::null_mut() };

	if unsafe { dladdr(Install as *const () as *const c_void, &mut Info) } != 0 && !Info.dli_fname.is_null() {
		let PathText = unsafe { std::ffi::CStr::from_ptr(Info.dli_fname) }.to_string_lossy().to_string();
		let Value = unsafe { Text(Raw, &PathText)? };
		unsafe { Set(Raw, Global, "__WATER_PROBE_PATH__", Value)? };
	}

	let Process = unsafe { Property(Raw, Global, "process")? };
	let GetBuiltin = unsafe { Property(Raw, Process, "getBuiltinModule")? };
	let VmName = unsafe { Text(Raw, "vm")? };
	let Vm = unsafe { Call(Raw, Process, GetBuiltin, &[VmName])? };
	let Run = unsafe { Property(Raw, Vm, "runInThisContext")? };
	let Source = unsafe { Text(Raw, Water::Probe::Bootstrap)? };

	let _Probe = unsafe { Call(Raw, Vm, Run, &[Source])? };

	Ok(())
}

fn ReadText(env:napi::sys::napi_env, Value:napi::sys::napi_value) -> Result<String> {
	let mut Length:usize = 0;

	Check(unsafe { napi::sys::napi_get_value_string_utf8(env, Value, std::ptr::null_mut(), 0, &mut Length) })?;

	let mut Buffer:Vec<u8> = vec![0u8; Length + 1];
	let mut Written:usize = 0;

	Check(unsafe {
		napi::sys::napi_get_value_string_utf8(env, Value, Buffer.as_mut_ptr() as *mut c_char, Buffer.len(), &mut Written)
	})?;
	Buffer.truncate(Written);

	Ok(String::from_utf8_lossy(&Buffer).to_string())
}

/// Drains the in-memory probe events as a JSON array string.
#[napi(js_name = "drain")]
pub fn Drain_Events(env:Env) -> Result<String> {
	let Raw = env.raw();
	let mut Global:napi::sys::napi_value = std::ptr::null_mut();

	Check(unsafe { napi::sys::napi_get_global(Raw, &mut Global) })?;

	let Probe = unsafe { Property(Raw, Global, "__waterProbe")? };
	let DrainText = unsafe { Property(Raw, Probe, "DrainText")? };
	let Value = unsafe { Call(Raw, Probe, DrainText, &[]) }?;

	ReadText(Raw, Value)
}

/// Module registration hook: installs the probe when the addon loads.
#[module_exports]
fn Exports(_exports:JsObject, env:Env) -> Result<()> {
	Install(&env)
}
