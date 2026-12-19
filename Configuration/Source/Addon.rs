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

use std::ffi::CString;
use std::os::raw::{c_char, c_void};

type NapiEnv = *mut c_void;
type NapiValue = *mut c_void;
type NapiStatus = i32;

unsafe extern "C" {
	fn napi_get_global(env:NapiEnv, result:*mut NapiValue) -> NapiStatus;
	fn napi_get_named_property(env:NapiEnv, object:NapiValue, utf8name:*const c_char, result:*mut NapiValue) -> NapiStatus;
	fn napi_set_named_property(env:NapiEnv, object:NapiValue, utf8name:*const c_char, value:NapiValue) -> NapiStatus;
	fn napi_call_function(env:NapiEnv, recv:NapiValue, func:NapiValue, argc:usize, argv:*const NapiValue, result:*mut NapiValue) -> NapiStatus;
	fn napi_create_string_utf8(env:NapiEnv, text:*const c_char, length:usize, result:*mut NapiValue) -> NapiStatus;
	fn dladdr(addr:*const c_void, info:*mut DlInfo) -> i32;
}

#[repr(C)]
struct DlInfo {
	dli_fname:*const c_char,
	dli_fbase:*mut c_void,
	dli_sname:*const c_char,
	dli_saddr:*mut c_void,
}

/// Embedded probe bootstrap (runs in the host context via `vm`).
pub const Bootstrap:&str = r##"(function () {
	if (globalThis.__waterProbe) return globalThis.__waterProbe;
	var Module = process.getBuiltinModule('node:module');
	var Path = process.getBuiltinModule('node:path');
	var OriginalFs = process.getBuiltinModule('node:fs');
	var AsyncHooks = process.getBuiltinModule('node:async_hooks');
	var Store = new AsyncHooks.AsyncLocalStorage();
	var WaterDir = process.env.WATER_DIR || Path.join(process.cwd(), '.water');
	var MaxDepth = Number(process.env.WATER_MAX_DEPTH || 8);
	var PreloadPath = globalThis.__WATER_PROBE_PATH__ || process.env.WATER_PROBE_PATH || '';
	var EventsFile = Path.join(WaterDir, 'events.jsonl');
	var Ready = false;

	var SizeOf = function (Value) {
		try {
			if (Value === undefined || Value === null) return 0;
			if (Buffer.isBuffer(Value) || Value instanceof Uint8Array) return Value.byteLength;
			if (typeof Value === 'string') return Buffer.byteLength(Value);
			if (typeof Value === 'number' || typeof Value === 'boolean') return 8;
			var Text = JSON.stringify(Value);
			return Text ? Buffer.byteLength(Text) : 0;
		} catch (Error) {
			return 0;
		}
	};

	var Record = function (Port, Args, Result, Ms, Error, Stack, Flow) {
		try {
			if (!Ready) {
				OriginalFs.mkdirSync(WaterDir, { recursive: true });
				Ready = true;
			}
			var Row = {
				Port: Port,
				ArgsBytes: SizeOf(Args),
				ResultBytes: SizeOf(Result),
				DurationMS: Math.max(0, Math.round(Ms)),
				Error: !!Error,
				Flow: Flow || process.env.WATER_FLOW || 'flow',
				Stack: Array.isArray(Stack) ? Stack.slice() : [],
				Pid: process.pid
			};
			OriginalFs.appendFileSync(EventsFile, JSON.stringify(Row) + '\n');
		} catch (Error) {}
	};

	var Wrap = function (Port, Fn) {
		var Wrapped = function () {
			var Args = Array.prototype.slice.call(arguments);
			var Current = Store.getStore();
			var ParentStack = Current ? Current.Stack : [];
			var Flow = Current ? Current.Flow : process.env.WATER_FLOW || 'flow';
			var Reentered = ParentStack.includes(Port);
			var Start = process.hrtime.bigint();

			if (Reentered || ParentStack.length >= MaxDepth) {
				Record(Port, Args, undefined, 0, false, ParentStack, Flow);
				return Store.run({ Stack: ParentStack, Flow: Flow }, function () { return Fn.apply(this, Args); });
			}

			var Next = { Stack: ParentStack.concat([Port]), Flow: Flow };
			try {
				var Result = Store.run(Next, function () { return Fn.apply(this, Args); });
				if (Result && typeof Result.then === 'function') {
					return Result.then(
						function (Value) {
							Record(Port, Args, Value, Number(process.hrtime.bigint() - Start) / 1e6, false, ParentStack, Flow);
							return Value;
						},
						function (Error) {
							Record(Port, Args, undefined, Number(process.hrtime.bigint() - Start) / 1e6, true, ParentStack, Flow);
							throw Error;
						}
					);
				}
				Record(Port, Args, Result, Number(process.hrtime.bigint() - Start) / 1e6, false, ParentStack, Flow);
				return Result;
			} catch (Error) {
				Record(Port, Args, undefined, Number(process.hrtime.bigint() - Start) / 1e6, true, ParentStack, Flow);
				throw Error;
			}
		};
		Object.defineProperty(Wrapped, 'name', { value: 'water:' + Port });
		return Wrapped;
	};

	var Proxies = new WeakMap();
	var WrapVSCode = function (Api, Prefix) {
		if (!Api || (typeof Api !== 'object' && typeof Api !== 'function')) return Api;
		if (Proxies.has(Api)) return Proxies.get(Api);
		var Wrapped = new Proxy(Api, {
			get: function (Target, Prop) {
				var Value = Reflect.get(Target, Prop, Target);
				if (typeof Prop !== 'string') return Value;
				var NextPrefix = Prefix ? Prefix + '/' + Prop : Prop;
				if (typeof Value === 'function') return Wrap('VSCodeApi/' + NextPrefix, Value.bind(Target));
				if (Value && typeof Value === 'object') return WrapVSCode(Value, NextPrefix);
				return Value;
			}
		});
		Proxies.set(Api, Wrapped);
		return Wrapped;
	};

	var Builtins = new Set(['fs', 'os', 'crypto', 'child_process', 'net', 'http', 'https', 'worker_threads', 'fs/promises']);
	var BuiltinCache = new WeakMap();
	var WrapBuiltin = function (Key, Loaded) {
		if (!Loaded || (typeof Loaded !== 'object' && typeof Loaded !== 'function')) return Loaded;
		if (BuiltinCache.has(Loaded)) return BuiltinCache.get(Loaded);
		var Prefix = 'Node/' + Key;
		var Wrapped = new Proxy(Loaded, {
			get: function (Target, Prop) {
				var Value = Reflect.get(Target, Prop, Target);
				if (typeof Prop !== 'string') return Value;
				if (typeof Value === 'function') return Wrap(Prefix + '/' + Prop, Value.bind(Target));
				if (Value && typeof Value === 'object' && Prop === 'promises') return WrapBuiltin(Key + '/promises', Value);
				return Value;
			}
		});
		BuiltinCache.set(Loaded, Wrapped);
		return Wrapped;
	};

	var HookRpc = function (RPCProtocol) {
		if (!RPCProtocol || !RPCProtocol.prototype || RPCProtocol.prototype.__waterHooked) return;
		var Original = RPCProtocol.prototype._remoteCall;
		if (typeof Original !== 'function') return;
		RPCProtocol.prototype._remoteCall = function (Proxy, Method, Args) {
			var Identifier = Proxy && (Proxy.identifier ? Proxy.identifier.value || Proxy.identifier : Proxy);
			var Name = typeof Method === 'string' ? Method : (Method && Method.name) || 'call';
			var Port = 'ExtHostRpc/' + (Identifier || 'RPC') + '/' + Name;
			return Wrap(Port, function () { return Original.apply(this, arguments); }).apply(this, arguments);
		};
		RPCProtocol.prototype.__waterHooked = true;
	};

	var MergeNodeOptions = function (Env) {
		if (!PreloadPath) return Env.NODE_OPTIONS || '';
		var Existing = Env.NODE_OPTIONS || '';
		if (Existing.indexOf(PreloadPath) !== -1) return Existing;
		return (Existing + ' --require ' + JSON.stringify(PreloadPath)).trim();
	};

	var InjectEnv = function (Options) {
		var Next = {};
		var Source = Options || {};
		Object.keys(Source).forEach(function (Key) { Next[Key] = Source[Key]; });
		var Env = {};
		var SourceEnv = Next.env || process.env;
		Object.keys(SourceEnv).forEach(function (Key) { Env[Key] = SourceEnv[Key]; });
		Env.NODE_OPTIONS = MergeNodeOptions(Env);
		Env.WATER_DIR = WaterDir;
		if (!Env.WATER_FLOW && process.env.WATER_FLOW) Env.WATER_FLOW = process.env.WATER_FLOW;
		Next.env = Env;
		if (PreloadPath && Array.isArray(Next.execArgv) && Next.execArgv.indexOf(PreloadPath) === -1) {
			Next.execArgv = Next.execArgv.concat(['--require', PreloadPath]);
		}
		return Next;
	};

	var PatchChildProcess = function (ChildProcess) {
		if (!ChildProcess || ChildProcess.__waterPatched) return ChildProcess;
		var Patch = function (Name) {
			var Original = ChildProcess[Name];
			if (typeof Original !== 'function') return;
			ChildProcess[Name] = function () {
				var Args = Array.prototype.slice.call(arguments);
				var LooksLikeOptions = function (Index) {
					var Value = Args[Index];
					return Value && typeof Value === 'object' && !Array.isArray(Value) && !Buffer.isBuffer(Value);
				};
				if (Name === 'exec') {
					if (LooksLikeOptions(1)) Args[1] = InjectEnv(Args[1]);
					else if (typeof Args[1] === 'function') Args.splice(1, 0, InjectEnv({}));
					else Args[1] = InjectEnv(Args[1]);
				} else if (Name === 'fork') {
					if (LooksLikeOptions(2)) Args[2] = InjectEnv(Args[2]);
					else if (LooksLikeOptions(1)) Args.splice(2, 0, InjectEnv({}));
					else Args.push(InjectEnv({}));
				} else if (Name === 'execFile') {
					if (LooksLikeOptions(2)) Args[2] = InjectEnv(Args[2]);
					else if (LooksLikeOptions(1)) Args.splice(2, 0, InjectEnv({}));
					else if (typeof Args[2] === 'function') Args.splice(2, 0, InjectEnv({}));
					else Args.push(InjectEnv({}));
				} else {
					if (LooksLikeOptions(2)) Args[2] = InjectEnv(Args[2]);
					else if (LooksLikeOptions(1)) Args.splice(2, 0, InjectEnv({}));
					else Args.push(InjectEnv({}));
				}
				var Wrapped = Wrap('Node/child_process/' + Name, function () { return Original.apply(this, Args); });
				return Wrapped();
			};
		};
		Patch('spawn');
		Patch('fork');
		Patch('execFile');
		Patch('exec');
		ChildProcess.__waterPatched = true;
		return ChildProcess;
	};

	var OriginalLoad = globalThis.__waterOriginalLoad || Module._load;
	globalThis.__waterOriginalLoad = OriginalLoad;
	Module._load = function (Request, Parent, IsMain) {
		var Loaded = OriginalLoad.apply(this, arguments);
		if (Request === 'vscode') return WrapVSCode(Loaded, '');
		if (typeof Request === 'string') {
			var Key = Request.replace(/^node:/, '');
			if (Key === 'child_process') return WrapBuiltin(Key, PatchChildProcess(Loaded));
			if (Builtins.has(Key)) return WrapBuiltin(Key, Loaded);
		}
		if (Loaded && typeof Loaded === 'object' && Loaded.RPCProtocol) HookRpc(Loaded.RPCProtocol);
		return Loaded;
	};

	if (PreloadPath && process.execArgv.indexOf(PreloadPath) === -1) {
		process.execArgv.push('--require', PreloadPath);
	}

	globalThis.__waterProbe = { WaterDir: WaterDir, EventsFile: EventsFile, MaxDepth: MaxDepth, PreloadPath: PreloadPath, Wrap: Wrap, Record: Record };
	return globalThis.__waterProbe;
})()"##;

fn Property(env:NapiEnv, object:NapiValue, name:&str) -> Result<NapiValue, ()> {
	let CName = CString::new(name).map_err(|_| ())?;
	let mut Result:NapiValue = std::ptr::null_mut();

	if unsafe { napi_get_named_property(env, object, CName.as_ptr(), &mut Result) } != 0 {
		return Err(());
	}

	Ok(Result)
}

fn Call(env:NapiEnv, recv:NapiValue, func:NapiValue, args:&[NapiValue]) -> Result<NapiValue, ()> {
	let mut Result:NapiValue = std::ptr::null_mut();
	let Pointer = if args.is_empty() { std::ptr::null() } else { args.as_ptr() };

	if unsafe { napi_call_function(env, recv, func, args.len(), Pointer, &mut Result) } != 0 {
		return Err(());
	}

	Ok(Result)
}

fn String(env:NapiEnv, text:&str) -> Result<NapiValue, ()> {
	let mut Result:NapiValue = std::ptr::null_mut();

	if unsafe { napi_create_string_utf8(env, text.as_ptr() as *const c_char, text.len(), &mut Result) } != 0 {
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
	let mut Info = DlInfo { dli_fname:std::ptr::null(), dli_fbase:std::ptr::null_mut(), dli_sname:std::ptr::null(), dli_saddr:std::ptr::null_mut() };

	if unsafe { dladdr(napi_register_module_v1 as *const () as *const c_void, &mut Info) } != 0 && !Info.dli_fname.is_null() {
		let PathText = unsafe { std::ffi::CStr::from_ptr(Info.dli_fname) }.to_string_lossy().to_string();
		if let (Ok(Name), Ok(Value)) = (CString::new("__WATER_PROBE_PATH__"), String(env, &PathText)) {
			let _ = unsafe { napi_set_named_property(env, Global, Name.as_ptr(), Value) };
		}
	}

	let Process = Property(env, Global, "process")?;
	let GetBuiltin = Property(env, Process, "getBuiltinModule")?;
	let Vm = Call(env, Process, GetBuiltin, &[String(env, "vm")?])?;
	let Run = Property(env, Vm, "runInThisContext")?;
	let Probe = Call(env, Vm, Run, &[String(env, Bootstrap)?])?;

	if let Ok(Name) = CString::new("probe") {
		let _ = unsafe { napi_set_named_property(env, exports, Name.as_ptr(), Probe) };
	}

	Ok(())
}

/// Node-API module entry point.
#[unsafe(no_mangle)]
pub extern "C" fn napi_register_module_v1(env:NapiEnv, exports:NapiValue) -> NapiValue {
	let _ = unsafe { Install(env, exports) };
	exports
}
