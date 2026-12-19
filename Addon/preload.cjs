'use strict';
// Surveyor probe: one file, self-cloning.
// Loaded with: NODE_OPTIONS="--require /path/to/preload.cjs" WATER_DIR=/path/to/water node app.js
// Records { Port, ArgsBytes, ResultBytes, DurationMS, Error, Flow, Stack } to
// <WATER_DIR>/events.jsonl. Wraps `vscode` (Proxy, never mutates), Node builtins,
// and RPCProtocol.prototype._remoteCall; propagates itself into child processes
// and worker threads.

const Module = require('node:module');
const Path = require('node:path');
const OriginalFs = require('node:fs');
const { AsyncLocalStorage } = require('node:async_hooks');

if (!globalThis.__waterProbe) {
	const WaterDir = process.env.WATER_DIR || Path.join(process.cwd(), '.water');
	const MaxDepth = Number(process.env.WATER_MAX_DEPTH || 8);
	const PreloadPath = __filename;
	const Store = new AsyncLocalStorage();
	const EventsFile = Path.join(WaterDir, 'events.jsonl');
	let Ready = false;

	const SizeOf = (Value) => {
		try {
			if (Value === undefined || Value === null) return 0;
			if (Buffer.isBuffer(Value) || Value instanceof Uint8Array) return Value.byteLength;
			if (typeof Value === 'string') return Buffer.byteLength(Value);
			if (typeof Value === 'number' || typeof Value === 'boolean') return 8;
			const Text = JSON.stringify(Value);
			return Text ? Buffer.byteLength(Text) : 0;
		} catch {
			return 0;
		}
	};

	const Record = (Port, Args, Result, Ms, Error, Stack, Flow) => {
		try {
			if (!Ready) {
				OriginalFs.mkdirSync(WaterDir, { recursive: true });
				Ready = true;
			}
			const Row = {
				Port,
				ArgsBytes: SizeOf(Args),
				ResultBytes: SizeOf(Result),
				DurationMS: Math.max(0, Math.round(Ms)),
				Error: !!Error,
				Flow: Flow || process.env.WATER_FLOW || 'flow',
				Stack: Array.isArray(Stack) ? Stack.slice() : [],
				Pid: process.pid
			};
			OriginalFs.appendFileSync(EventsFile, JSON.stringify(Row) + '\n');
		} catch {}
	};

	const Wrap = (Port, Fn) => {
		const Wrapped = function (...Args) {
			const Current = Store.getStore();
			const ParentStack = Current ? Current.Stack : [];
			const Flow = Current ? Current.Flow : process.env.WATER_FLOW || 'flow';
			const Reentered = ParentStack.includes(Port);
			const Start = process.hrtime.bigint();

			if (Reentered || ParentStack.length >= MaxDepth) {
				// Record the re-entry with the caller stack (which contains Port)
				// so Water clones the tile instead of recursing.
				Record(Port, Args, undefined, 0, false, ParentStack, Flow);
				return Store.run({ Stack: ParentStack, Flow }, () => Fn.apply(this, Args));
			}

			const Next = { Stack: ParentStack.concat([Port]), Flow };
			try {
				const Result = Store.run(Next, () => Fn.apply(this, Args));
				if (Result && typeof Result.then === 'function') {
					return Result.then(
						(Value) => {
							Record(Port, Args, Value, Number(process.hrtime.bigint() - Start) / 1e6, false, ParentStack, Flow);
							return Value;
						},
						(Error) => {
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
		Object.defineProperty(Wrapped, 'name', { value: `water:${Port}` });
		return Wrapped;
	};

	const Proxies = new WeakMap();
	const WrapVSCode = (Api, Prefix) => {
		if (!Api || (typeof Api !== 'object' && typeof Api !== 'function')) return Api;
		if (Proxies.has(Api)) return Proxies.get(Api);
		const Wrapped = new Proxy(Api, {
			get(Target, Prop, Receiver) {
				const Value = Reflect.get(Target, Prop, Target);
				if (typeof Prop !== 'string') return Value;
				const NextPrefix = Prefix ? `${Prefix}/${Prop}` : Prop;
				if (typeof Value === 'function') {
					return Wrap(`VSCodeApi/${NextPrefix}`, Value.bind(Target));
				}
				if (Value && typeof Value === 'object') {
					return WrapVSCode(Value, NextPrefix);
				}
				return Value;
			}
		});
		Proxies.set(Api, Wrapped);
		return Wrapped;
	};

	const Builtins = new Set([
		'fs', 'os', 'crypto', 'child_process', 'net', 'http', 'https', 'worker_threads', 'fs/promises'
	]);
	const BuiltinCache = new WeakMap();
	const WrapBuiltin = (Key, Loaded) => {
		if (!Loaded || (typeof Loaded !== 'object' && typeof Loaded !== 'function')) return Loaded;
		if (BuiltinCache.has(Loaded)) return BuiltinCache.get(Loaded);
		const Prefix = `Node/${Key}`;
		const Wrapped = new Proxy(Loaded, {
			get(Target, Prop) {
				const Value = Reflect.get(Target, Prop, Target);
				if (typeof Prop !== 'string') return Value;
				if (typeof Value === 'function') {
					return Wrap(`${Prefix}/${Prop}`, Value.bind(Target));
				}
				if (Value && typeof Value === 'object' && Prop === 'promises') {
					return WrapBuiltin(`${Key}/promises`, Value);
				}
				return Value;
			}
		});
		BuiltinCache.set(Loaded, Wrapped);
		return Wrapped;
	};

	const HookRpc = (RPCProtocol) => {
		if (!RPCProtocol || !RPCProtocol.prototype || RPCProtocol.prototype.__waterHooked) return;
		const Original = RPCProtocol.prototype._remoteCall;
		if (typeof Original !== 'function') return;
		RPCProtocol.prototype._remoteCall = function (Proxy, Method, Args) {
			const Identifier = Proxy && (Proxy.identifier ? Proxy.identifier.value || Proxy.identifier : Proxy);
			const Name = typeof Method === 'string' ? Method : (Method && Method.name) || 'call';
			const Port = `ExtHostRpc/${Identifier || 'RPC'}/${Name}`;
			return Wrap(Port, () => Original.apply(this, arguments))();
		};
		RPCProtocol.prototype.__waterHooked = true;
	};

	const MergeNodeOptions = (Env) => {
		const Existing = Env.NODE_OPTIONS || '';
		const Flag = `--require ${JSON.stringify(PreloadPath)}`;
		if (Existing.includes(PreloadPath)) return Existing;
		return `${Existing} ${Flag}`.trim();
	};

	const InjectEnv = (Options) => {
		const Next = { ...(Options || {}) };
		const Env = { ...(Next.env || process.env) };
		Env.NODE_OPTIONS = MergeNodeOptions(Env);
		Env.WATER_DIR = WaterDir;
		if (!Env.WATER_FLOW && process.env.WATER_FLOW) Env.WATER_FLOW = process.env.WATER_FLOW;
		Next.env = Env;
		if (Array.isArray(Next.execArgv) && !Next.execArgv.includes(PreloadPath)) {
			Next.execArgv = Next.execArgv.concat(['--require', PreloadPath]);
		}
		return Next;
	};

	const PatchChildProcess = (ChildProcess) => {
		if (!ChildProcess || ChildProcess.__waterPatched) return ChildProcess;
		const Patch = (Name, WithExecArgv) => {
			const Original = ChildProcess[Name];
			if (typeof Original !== 'function') return;
			ChildProcess[Name] = function (...Args) {
				// spawn(command, args?, options?), fork(modulePath, args?, options?), execFile(file, args?, options?, cb), exec(command, options?, cb)
				const Last = Args[Args.length - 1];
				const LooksLikeOptions = (Index) => {
					const Value = Args[Index];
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
				const Wrapped = Wrap(`Node/child_process/${Name}`, () => Original.apply(this, Args));
				return Wrapped();
			};
		};
		Patch('spawn', false);
		Patch('fork', true);
		Patch('execFile', false);
		Patch('exec', false);
		ChildProcess.__waterPatched = true;
		return ChildProcess;
	};

	const OriginalLoad = Module._load;
	Module._load = function (Request, Parent, IsMain) {
		const Loaded = OriginalLoad.apply(this, arguments);
		if (Request === 'vscode') return WrapVSCode(Loaded, '');
		if (typeof Request === 'string') {
			const Key = Request.replace(/^node:/, '');
			if (Key === 'child_process') {
				const Patched = PatchChildProcess(Loaded);
				return WrapBuiltin(Key, Patched);
			}
			if (Builtins.has(Key)) return WrapBuiltin(Key, Loaded);
		}
		if (Loaded && typeof Loaded === 'object' && Loaded.RPCProtocol) {
			HookRpc(Loaded.RPCProtocol);
		}
		return Loaded;
	};

	// Workers and fork children inherit process.execArgv.
	if (!process.execArgv.includes(PreloadPath)) {
		process.execArgv.push('--require', PreloadPath);
	}

	globalThis.__waterProbe = { WaterDir, EventsFile, MaxDepth, PreloadPath, Wrap, Record };
}

module.exports = globalThis.__waterProbe;
