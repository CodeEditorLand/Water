//! # Addon: the probe as a napi-rs addon (`probe.node`)
//!
//! ## What this is
//!
//! A napi-rs addon crate (`napi_build::setup()` in `build.rs`, module
//! registration by the `napi` crate, `#[module_exports]` from `napi-derive`).
//! On load it sets `globalThis.__waterNative` (its own exports: `record`,
//! `drain`), `globalThis.__waterParams` (parameters: `MaxDepth`, `MaxEvents`,
//! `Flow`, `ProbePath`, `Pid`) and `globalThis.__WATER_PROBE_PATH__`, then runs
//! the compiled probe bootstrap (`Water::Probe::Bootstrap`) in the host
//! context via `process.getBuiltinModule('vm').runInThisContext`.
//!
//! Events live in this addon's Rust memory (`record` pushes, `drain` takes and
//! serializes with `serde_json`); the probe JS never touches files, buffers or
//! JSON - it only wraps calls and hands values to `record`.
//!
//! ## What it refuses
//!
//! - A host without `process.getBuiltinModule` or `vm.runInThisContext`: the
//!   install returns a napi error and the addon refuses to load.

use napi::{Env, JsObject, NapiRaw, Result};
use napi_derive::{module_exports, napi};
use std::os::raw::{c_char, c_void};
use std::sync::{Mutex, OnceLock};

mod Probe;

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

#[derive(Clone)]
struct Row {
	Port:String,
	ArgsBytes:u32,
	ResultBytes:u32,
	DurationMS:u32,
	Error:bool,
	Flow:String,
	Stack:Vec<String>,
	Pid:u32,
}

static Store:OnceLock<Mutex<Vec<Row>>> = OnceLock::new();

fn Events() -> &'static Mutex<Vec<Row>> {
	Store.get_or_init(|| Mutex::new(Vec::new()))
}

fn EnvNumber(Name:&str, Fallback:i32) -> i32 {
	std::env::var(Name)
		.ok()
		.and_then(|Item| Item.parse::<i32>().ok())
		.unwrap_or(Fallback)
}

fn MaxEvents() -> usize {
	EnvNumber("WATER_MAX_EVENTS", 100000).max(1) as usize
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

unsafe fn Int(env:napi::sys::napi_env, Value:i32) -> Result<napi::sys::napi_value> {
	let mut Result:napi::sys::napi_value = std::ptr::null_mut();

	Check(unsafe { napi::sys::napi_create_int32(env, Value, &mut Result) })?;

	Ok(Result)
}

unsafe fn NewObject(env:napi::sys::napi_env) -> Result<napi::sys::napi_value> {
	let mut Result:napi::sys::napi_value = std::ptr::null_mut();

	Check(unsafe { napi::sys::napi_create_object(env, &mut Result) })?;

	Ok(Result)
}

fn AddonPath() -> String {
	let mut Info = DlInfo { dli_fname:std::ptr::null(), dli_fbase:std::ptr::null_mut(), dli_sname:std::ptr::null(), dli_saddr:std::ptr::null_mut() };

	if unsafe { dladdr(Install as *const () as *const c_void, &mut Info) } != 0 && !Info.dli_fname.is_null() {
		return unsafe { std::ffi::CStr::from_ptr(Info.dli_fname) }.to_string_lossy().to_string();
	}

	String::new()
}

/// Runs the probe bootstrap in the host context.
fn Install(env:&Env, ExportsRaw:napi::sys::napi_value) -> Result<()> {
	let Raw = env.raw();
	let mut Global:napi::sys::napi_value = std::ptr::null_mut();

	Check(unsafe { napi::sys::napi_get_global(Raw, &mut Global) })?;

	let PathText = AddonPath();
	let Flow = std::env::var("WATER_FLOW").unwrap_or_else(|_| "flow".to_string());

	// Parameters are supplied by the addon, not read by the probe.
	let Params = unsafe { NewObject(Raw)? };
	unsafe { Set(Raw, Params, "MaxDepth", Int(Raw, EnvNumber("WATER_MAX_DEPTH", 8))?) }?;
	unsafe { Set(Raw, Params, "MaxEvents", Int(Raw, MaxEvents() as i32)?) }?;
	unsafe { Set(Raw, Params, "Flow", Text(Raw, &Flow)?) }?;
	unsafe { Set(Raw, Params, "ProbePath", Text(Raw, &PathText)?) }?;
	unsafe { Set(Raw, Params, "Pid", Int(Raw, std::process::id() as i32)?) }?;
	unsafe { Set(Raw, Global, "__waterParams", Params) }?;
	unsafe { Set(Raw, Global, "__waterNative", ExportsRaw) }?;
	unsafe { Set(Raw, Global, "__WATER_PROBE_PATH__", Text(Raw, &PathText)?) }?;

	let Process = unsafe { Property(Raw, Global, "process")? };
	let GetBuiltin = unsafe { Property(Raw, Process, "getBuiltinModule")? };
	let Vm = unsafe { Call(Raw, Process, GetBuiltin, &[unsafe { Text(Raw, "vm")? }])? };
	let Run = unsafe { Property(Raw, Vm, "runInThisContext")? };
	let Source = unsafe { Text(Raw, crate::Probe::Bootstrap)? };

	let _Probe = unsafe { Call(Raw, Vm, Run, &[Source])? };

	Ok(())
}

/// Records one observed call into the addon's in-memory store.
#[napi(js_name = "record")]
pub fn Record_Event(Port:String, ArgsBytes:u32, ResultBytes:u32, DurationMS:u32, Error:bool, Flow:String, Stack:Vec<String>) -> Result<()> {
	let mut Guard = Events().lock().map_err(|_| napi::Error::from_reason("store poisoned"))?;

	Guard.push(Row { Port, ArgsBytes, ResultBytes, DurationMS, Error, Flow, Stack, Pid:std::process::id() });

	let Cap = MaxEvents();

	if Guard.len() > Cap {
		let Drop = Guard.len() - Cap;
		Guard.drain(0..Drop);
	}

	Ok(())
}

/// Takes the in-memory events and returns them as a JSON array string.
#[napi(js_name = "drain")]
pub fn Drain_Events() -> Result<String> {
	let Rows:Vec<Row> = {
		let mut Guard = Events().lock().map_err(|_| napi::Error::from_reason("store poisoned"))?;

		std::mem::take(&mut *Guard)
	};
	let Items:Vec<serde_json::Value> = Rows
		.into_iter()
		.map(|Row| {
			serde_json::json!({
				"Port": Row.Port,
				"ArgsBytes": Row.ArgsBytes,
				"ResultBytes": Row.ResultBytes,
				"DurationMS": Row.DurationMS,
				"Error": Row.Error,
				"Flow": Row.Flow,
				"Stack": Row.Stack,
				"Pid": Row.Pid
			})
		})
		.collect();

	serde_json::to_string(&Items).map_err(|Error| napi::Error::from_reason(Error.to_string()))
}

/// Module registration hook: exposes `record`/`drain`, sets the parameters and
/// installs the probe when the addon loads.
#[module_exports]
fn Exports(exports:JsObject, env:Env) -> Result<()> {
	let RawExports = unsafe { exports.raw() };

	Install(&env, RawExports)
}
