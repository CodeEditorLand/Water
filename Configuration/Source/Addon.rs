//! # Water::Addon: native Node-API addon (`probe.node`)
//!
//! ## What this is
//!
//! A cdylib exporting `napi_register_module_v1`: on load it resolves its own
//! path via `dladdr`, then runs the embedded probe bootstrap in the host
//! context (`process.getBuiltinModule('vm').runInThisContext`). No `.cjs` or
//! `.ts` file ships: the artifact is one `.node` addon. The bootstrap wraps
//! `vscode` (Proxy), Node builtins, `RPCProtocol.prototype._remoteCall` and
//! `child_process`, tracks the call stack via `AsyncLocalStorage`, records
//! re-entry, propagates itself into children (`NODE_OPTIONS=--require
//! <probe.node>`), and appends `events.jsonl`.
//!
//! ## What it refuses
//!
//! - A host without `process.getBuiltinModule` or `vm.runInThisContext`: the
//!   install is skipped and the addon still loads.

use std::{
	ffi::CString,
	os::raw::{c_char, c_void},
};

type NapiEnv = *mut c_void;
type NapiValue = *mut c_void;
type NapiStatus = i32;

unsafe extern "C" {
	fn napi_get_global(env:NapiEnv, result:*mut NapiValue) -> NapiStatus;
	fn napi_get_named_property(
		env:NapiEnv,
		object:NapiValue,
		utf8name:*const c_char,
		result:*mut NapiValue,
	) -> NapiStatus;
	fn napi_set_named_property(
		env:NapiEnv,
		object:NapiValue,
		utf8name:*const c_char,
		value:NapiValue,
	) -> NapiStatus;
	fn napi_call_function(
		env:NapiEnv,
		recv:NapiValue,
		func:NapiValue,
		argc:usize,
		argv:*const NapiValue,
		result:*mut NapiValue,
	) -> NapiStatus;
	fn napi_create_string_utf8(
		env:NapiEnv,
		text:*const c_char,
		length:usize,
		result:*mut NapiValue,
	) -> NapiStatus;
	fn dladdr(addr:*const c_void, info:*mut DlInfo) -> i32;
}

#[repr(C)]
struct DlInfo {
	dli_fname:*const c_char,
	dli_fbase:*mut c_void,
	dli_sname:*const c_char,
	dli_saddr:*mut c_void,
}

/// Tracks the probe source so cargo rebuilds when it changes.
const _ProbeSource:&str = include_str!("../../Addon/Probe.ts");

/// Embedded probe bootstrap: `Addon/Probe.ts` compiled by Rest at compile
/// time (inside the `Compile::Probe!` expansion; no build script).
pub const Bootstrap:&str = Compile::Probe!("Addon/Probe.ts");

fn Property(env:NapiEnv, object:NapiValue, name:&str) -> Result<NapiValue, ()> {
	let CName = CString::new(name).map_err(|_| ())?;
	let mut Result:NapiValue = std::ptr::null_mut();

	if unsafe {
		napi_get_named_property(env, object, CName.as_ptr(), &mut Result)
	} != 0
	{
		return Err(());
	}

	Ok(Result)
}

fn Call(
	env:NapiEnv,
	recv:NapiValue,
	func:NapiValue,
	args:&[NapiValue],
) -> Result<NapiValue, ()> {
	let mut Result:NapiValue = std::ptr::null_mut();
	let Pointer =
		if args.is_empty() { std::ptr::null() } else { args.as_ptr() };

	if unsafe {
		napi_call_function(env, recv, func, args.len(), Pointer, &mut Result)
	} != 0
	{
		return Err(());
	}

	Ok(Result)
}

fn String(env:NapiEnv, text:&str) -> Result<NapiValue, ()> {
	let mut Result:NapiValue = std::ptr::null_mut();

	if unsafe {
		napi_create_string_utf8(
			env,
			text.as_ptr() as *const c_char,
			text.len(),
			&mut Result,
		)
	} != 0
	{
		return Err(());
	}

	Ok(Result)
}

unsafe fn Install(env:NapiEnv, exports:NapiValue) -> Result<(), ()> {
	let mut Global:NapiValue = std::ptr::null_mut();

	if unsafe { napi_get_global(env, &mut Global) } != 0 {
		return Err(());
	}

	// Resolve the addon path via dladdr so children can `--require probe.node`.
	let mut Info = DlInfo {
		dli_fname:std::ptr::null(),
		dli_fbase:std::ptr::null_mut(),
		dli_sname:std::ptr::null(),
		dli_saddr:std::ptr::null_mut(),
	};

	if unsafe {
		dladdr(napi_register_module_v1 as *const () as *const c_void, &mut Info)
	} != 0
		&& !Info.dli_fname.is_null()
	{
		let PathText = unsafe { std::ffi::CStr::from_ptr(Info.dli_fname) }
			.to_string_lossy()
			.to_string();
		if let (Ok(Name), Ok(Value)) =
			(CString::new("__WATER_PROBE_PATH__"), String(env, &PathText))
		{
			let _ = unsafe {
				napi_set_named_property(env, Global, Name.as_ptr(), Value)
			};
		}
	}

	let Process = Property(env, Global, "process")?;
	let GetBuiltin = Property(env, Process, "getBuiltinModule")?;
	let Vm = Call(env, Process, GetBuiltin, &[String(env, "vm")?])?;
	let Run = Property(env, Vm, "runInThisContext")?;
	let Probe = Call(env, Vm, Run, &[String(env, Bootstrap)?])?;

	if let Ok(Name) = CString::new("probe") {
		let _ = unsafe {
			napi_set_named_property(env, exports, Name.as_ptr(), Probe)
		};
	}

	Ok(())
}

/// Node-API module entry point.
#[unsafe(no_mangle)]
pub extern "C" fn napi_register_module_v1(
	env:NapiEnv,
	exports:NapiValue,
) -> NapiValue {
	let _ = unsafe { Install(env, exports) };
	exports
}
