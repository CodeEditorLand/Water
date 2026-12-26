//! # Addon::Exports::Install: expose the native side and run the probe
//!
//! ## Contract
//!
//! - `Fn(env:&Env, ExportsRaw:napi_value) -> napi::Result<()>`: sets
//!   `Events::Ring::Armed` from `WATER_ARMED` (`"1"` true, otherwise false),
//!   opens the durable store from env via `Ledger::Open_From_Env`, exposes
//!   `__WaterParams` (`MaxDepth`, `MaxEvents`, `Flow`, `ProbePath`, `PID`,
//!   `Surface`, `Hook`, `Weave`), `__WaterNative` (the exports handle), and
//!   `__WATER_PROBE_PATH__` on the JS global, then runs `Probe::Probe::Const`
//!   through `process.getBuiltinModule('vm').runInThisContext`.
//! - Refuses a store open failure with `Events_Store_Open_Failed: <Error>`
//!   (mechanism: `napi::Result` via `map_err`).
//! - Refuses a napi failure while reading globals or properties, creating
//!   values, setting globals, or calling the vm function when a step returns
//!   non-`napi_ok` (mechanism: `napi::Result` via `Check::Fn` and `?`).
//!
//! ## Limits
//!
//! - Does not verify that `process.getBuiltinModule` or `vm.runInThisContext`
//!   are functions before calling; a missing property surfaces only when the
//!   napi call fails.
//! - Does not roll back already-set globals or the opened store when a later
//!   step fails.
//! - Does not interpret `WATER_ARMED` beyond equality to `"1"`.

/// Installs the native surface, opens the durable store, and runs the probe
/// bootstrap.
pub fn Fn(env:&Env, ExportsRaw:napi::sys::napi_value) -> napi::Result<()> {

	Events::Ring::Armed::Set::Fn(
		std::env::var("WATER_ARMED").map(|Item| Item == "1").unwrap_or(false),
	);

	crate::Store::Ledger::Open_From_Env::Fn().map_err(|Error| {
		napi::Error::from_reason(format!("Events_Store_Open_Failed: {}", Error))
	})?;

	let Raw = env.raw();

	let mut Global:napi::sys::napi_value = std::ptr::null_mut();

	crate::Napi::Check::Fn(unsafe {
		napi::sys::napi_get_global(Raw, &mut Global)
	})?;

	let PathText = crate::Probe::Path::Fn();

	let Params = Events::Parameters::Fn::Fn(&PathText);

	let Object = unsafe { crate::Napi::NewObject::Fn(Raw)? };

	unsafe {
		crate::Napi::Set::Fn(
			Raw,

			Object,

			"MaxDepth",

			crate::Napi::Int::Fn(Raw, Params.MaxDepth)?,
		)?
	};

	unsafe {
		crate::Napi::Set::Fn(
			Raw,

			Object,

			"MaxEvents",

			crate::Napi::Int::Fn(Raw, Params.MaxEvents)?,
		)?
	};

	unsafe {
		crate::Napi::Set::Fn(
			Raw,

			Object,

			"Flow",

			crate::Napi::Text::Fn(Raw, &Params.Flow)?,
		)?
	};

	unsafe {
		crate::Napi::Set::Fn(
			Raw,

			Object,

			"ProbePath",

			crate::Napi::Text::Fn(Raw, &Params.ProbePath)?,
		)?
	};

	unsafe {
		crate::Napi::Set::Fn(
			Raw,

			Object,

			"PID",

			crate::Napi::Int::Fn(Raw, Params.PID)?,
		)?
	};

	unsafe {
		crate::Napi::Set::Fn(
			Raw,

			Object,

			"Surface",

			crate::Napi::Array::Fn(Raw, &Params.Surface)?,
		)?
	};

	unsafe {
		crate::Napi::Set::Fn(
			Raw,

			Object,

			"Hook",

			crate::Napi::Array::Fn(Raw, &Params.Hook)?,
		)?
	};

	unsafe {
		crate::Napi::Set::Fn(
			Raw,

			Object,

			"Weave",

			crate::Napi::Text::Fn(Raw, &Params.Weave)?,
		)?
	};

	unsafe { crate::Napi::Set::Fn(Raw, Global, "__WaterParams", Object)? };

	unsafe { crate::Napi::Set::Fn(Raw, Global, "__WaterNative", ExportsRaw)? };

	unsafe {
		crate::Napi::Set::Fn(
			Raw,

			Global,

			"__WATER_PROBE_PATH__",

			crate::Napi::Text::Fn(Raw, &PathText)?,
		)?
	};

	let Process = unsafe { crate::Napi::Property::Fn(Raw, Global, "process")? };

	let GetBuiltin =
		unsafe { crate::Napi::Property::Fn(Raw, Process, "getBuiltinModule")? };

	let Vm = unsafe {
		crate::Napi::Call::Fn(
			Raw,

			Process,

			GetBuiltin,

			&[crate::Napi::Text::Fn(Raw, "vm")?],
		)?
	};

	let Run =
		unsafe { crate::Napi::Property::Fn(Raw, Vm, "runInThisContext")? };

	let Source =
		unsafe { crate::Napi::Text::Fn(Raw, crate::Probe::Probe::Const)? };

	let _Probe = unsafe { crate::Napi::Call::Fn(Raw, Vm, Run, &[Source])? };

	Ok(())
}

use napi::Env;
