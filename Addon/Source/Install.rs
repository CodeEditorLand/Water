//! # Addon::Install: expose the native side and run the probe
//!
//! ## What this is
//!
//! Sets `globalThis.__WaterNative` (exports: `record`, `drain`),
//! `globalThis.__WaterParams` (from `Events::Parameters::Fn`: `MaxDepth`,
//! `MaxEvents`, `Flow`, `ProbePath`, `PID`, `Surface`, `Hook`, `Weave`),
//! `globalThis.__WATER_PROBE_PATH__`, then runs `Probe::Bootstrap` in the host
//! context via `process.getBuiltinModule('vm').runInThisContext`.
//!
//! ## What it refuses
//!
//! - A host without `process.getBuiltinModule` or `vm.runInThisContext`: a napi
//!   error is returned.

use napi::Env;

/// Installs the native surface and runs the probe bootstrap.
pub fn Fn(env:&Env, ExportsRaw:napi::sys::napi_value) -> napi::Result<()> {
	Events::Armed::Set(
		std::env::var("WATER_ARMED").map(|Item| Item == "1").unwrap_or(false),
	);

	crate::Ledger::Open_From_Env().map_err(|Error| {
		napi::Error::from_reason(format!("Events_Store_Open_Failed: {}", Error))
	})?;

	let Raw = env.raw();

	let mut Global:napi::sys::napi_value = std::ptr::null_mut();

	crate::Check::Fn(unsafe { napi::sys::napi_get_global(Raw, &mut Global) })?;

	let PathText = crate::Path::Fn();

	let Params = Events::Parameters::Fn::Fn(&PathText);

	let Object = unsafe { crate::NewObject::Fn(Raw)? };

	unsafe {
		crate::Set::Fn(
			Raw,
			Object,
			"MaxDepth",
			crate::Int::Fn(Raw, Params.MaxDepth)?,
		)?
	};

	unsafe {
		crate::Set::Fn(
			Raw,
			Object,
			"MaxEvents",
			crate::Int::Fn(Raw, Params.MaxEvents)?,
		)?
	};

	unsafe {
		crate::Set::Fn(
			Raw,
			Object,
			"Flow",
			crate::Text::Fn(Raw, &Params.Flow)?,
		)?
	};

	unsafe {
		crate::Set::Fn(
			Raw,
			Object,
			"ProbePath",
			crate::Text::Fn(Raw, &Params.ProbePath)?,
		)?
	};

	unsafe {
		crate::Set::Fn(Raw, Object, "PID", crate::Int::Fn(Raw, Params.PID)?)?
	};

	unsafe {
		crate::Set::Fn(
			Raw,
			Object,
			"Surface",
			crate::Array::Fn(Raw, &Params.Surface)?,
		)?
	};

	unsafe {
		crate::Set::Fn(
			Raw,
			Object,
			"Hook",
			crate::Array::Fn(Raw, &Params.Hook)?,
		)?
	};

	unsafe {
		crate::Set::Fn(
			Raw,
			Object,
			"Weave",
			crate::Text::Fn(Raw, &Params.Weave)?,
		)?
	};

	unsafe { crate::Set::Fn(Raw, Global, "__WaterParams", Object)? };

	unsafe { crate::Set::Fn(Raw, Global, "__WaterNative", ExportsRaw)? };

	unsafe {
		crate::Set::Fn(
			Raw,
			Global,
			"__WATER_PROBE_PATH__",
			crate::Text::Fn(Raw, &PathText)?,
		)?
	};

	let Process = unsafe { crate::Property::Fn(Raw, Global, "process")? };

	let GetBuiltin =
		unsafe { crate::Property::Fn(Raw, Process, "getBuiltinModule")? };

	let Vm = unsafe {
		crate::Call::Fn(
			Raw,
			Process,
			GetBuiltin,
			&[crate::Text::Fn(Raw, "vm")?],
		)?
	};

	let Run = unsafe { crate::Property::Fn(Raw, Vm, "runInThisContext")? };

	let Source = unsafe { crate::Text::Fn(Raw, crate::Probe::Bootstrap)? };

	let _Probe = unsafe { crate::Call::Fn(Raw, Vm, Run, &[Source])? };

	Ok(())
}
