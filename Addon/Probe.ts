// Surveyor probe (TypeScript source; compiled by Rest into Bootstrap.js and
// embedded in the native addon at build time).
//
// Runs in the host context: wraps `vscode` (Proxy), Node builtins,
// RPCProtocol.prototype._remoteCall and child_process; tracks the call stack
// with AsyncLocalStorage; records re-entry; propagates into children via
// NODE_OPTIONS=--require <probe.node>; keeps events in memory (no file) and
// forwards child events over process.send when an IPC channel exists.

declare const process: any;
declare const Buffer: any;
declare const Proxy: any;
declare const Reflect: any;
declare const WeakMap: any;
declare const Set: any;
declare const JSON: any;
declare const Object: any;
declare const Array: any;
declare const Number: any;
declare const Math: any;
declare const globalThis: any;

(function (): any {
	if (globalThis.__waterProbe) return globalThis.__waterProbe;

	const Module: any = process.getBuiltinModule("node:module");
	const AsyncHooks: any = process.getBuiltinModule("node:async_hooks");
	const Store: any = new AsyncHooks.AsyncLocalStorage();
	const MaxDepth: number = Number(process.env.WATER_MAX_DEPTH || 8);
	const MaxEvents: number = Number(process.env.WATER_MAX_EVENTS || 100000);
	const PreloadPath: string =
		globalThis.__WATER_PROBE_PATH__ || process.env.WATER_PROBE_PATH || "";
	const Events: any[] = [];

	const SizeOf = (Value: any): number => {
		try {
			if (Value === undefined || Value === null) return 0;
			if (Buffer.isBuffer(Value) || Value instanceof Uint8Array)
				return Value.byteLength;
			if (typeof Value === "string") return Buffer.byteLength(Value);
			if (typeof Value === "number" || typeof Value === "boolean")
				return 8;
			const Text = JSON.stringify(Value);
			return Text ? Buffer.byteLength(Text) : 0;
		} catch (Error) {
			return 0;
		}
	};

	const Push = (Row: any): void => {
		Events.push(Row);
		if (Events.length > MaxEvents)
			Events.splice(0, Events.length - MaxEvents);
	};

	const Record = (
		Port: string,
		Args: any,
		Result: any,
		Ms: number,
		Error: any,
		Stack: string[],
		Flow: string,
	): void => {
		try {
			const Row = {
				Port: Port,
				ArgsBytes: SizeOf(Args),
				ResultBytes: SizeOf(Result),
				DurationMS: Math.max(0, Math.round(Ms)),
				Error: !!Error,
				Flow: Flow || process.env.WATER_FLOW || "flow",
				Stack: Array.isArray(Stack) ? Stack.slice() : [],
				Pid: process.pid,
			};
			Push(Row);
			if (typeof process.send === "function") {
				try {
					process.send({ __water: Row });
				} catch (Error) {}
			}
		} catch (Error) {}
	};

	const Wrap = (Port: string, Fn: (...Args: any[]) => any): any => {
		const Wrapped = function (this: any, ...Args: any[]): any {
			const Current: any = Store.getStore();
			const ParentStack: string[] = Current ? Current.Stack : [];
			const Flow: string = Current
				? Current.Flow
				: process.env.WATER_FLOW || "flow";
			const Reentered: boolean = ParentStack.includes(Port);
			const Start: any = process.hrtime.bigint();

			if (Reentered || ParentStack.length >= MaxDepth) {
				Record(Port, Args, undefined, 0, false, ParentStack, Flow);
				return Store.run({ Stack: ParentStack, Flow: Flow }, () =>
					Fn.apply(this, Args),
				);
			}

			const Next = { Stack: ParentStack.concat([Port]), Flow: Flow };
			try {
				const Result: any = Store.run(Next, () => Fn.apply(this, Args));
				if (Result && typeof Result.then === "function") {
					return Result.then(
						(Value: any): any => {
							Record(
								Port,
								Args,
								Value,
								Number(process.hrtime.bigint() - Start) / 1e6,
								false,
								ParentStack,
								Flow,
							);
							return Value;
						},
						(Error: any): any => {
							Record(
								Port,
								Args,
								undefined,
								Number(process.hrtime.bigint() - Start) / 1e6,
								true,
								ParentStack,
								Flow,
							);
							throw Error;
						},
					);
				}
				Record(
					Port,
					Args,
					Result,
					Number(process.hrtime.bigint() - Start) / 1e6,
					false,
					ParentStack,
					Flow,
				);
				return Result;
			} catch (Error) {
				Record(
					Port,
					Args,
					undefined,
					Number(process.hrtime.bigint() - Start) / 1e6,
					true,
					ParentStack,
					Flow,
				);
				throw Error;
			}
		};
		Object.defineProperty(Wrapped, "name", { value: "water:" + Port });
		return Wrapped;
	};

	const Proxies = new WeakMap();
	const WrapVSCode = (Api: any, Prefix: string): any => {
		if (!Api || (typeof Api !== "object" && typeof Api !== "function"))
			return Api;
		if (Proxies.has(Api)) return Proxies.get(Api);
		const Wrapped = new Proxy(Api, {
			get(Target: any, Prop: any): any {
				const Value = Reflect.get(Target, Prop, Target);
				if (typeof Prop !== "string") return Value;
				const NextPrefix: string = Prefix ? Prefix + "/" + Prop : Prop;
				if (typeof Value === "function")
					return Wrap("VSCodeApi/" + NextPrefix, Value.bind(Target));
				if (Value && typeof Value === "object")
					return WrapVSCode(Value, NextPrefix);
				return Value;
			},
		});
		Proxies.set(Api, Wrapped);
		return Wrapped;
	};

	const Builtins = new Set([
		"fs",
		"os",
		"crypto",
		"child_process",
		"net",
		"http",
		"https",
		"worker_threads",
		"fs/promises",
	]);
	const BuiltinCache = new WeakMap();
	const WrapBuiltin = (Key: string, Loaded: any): any => {
		if (
			!Loaded ||
			(typeof Loaded !== "object" && typeof Loaded !== "function")
		)
			return Loaded;
		if (BuiltinCache.has(Loaded)) return BuiltinCache.get(Loaded);
		const Prefix: string = "Node/" + Key;
		const Wrapped = new Proxy(Loaded, {
			get(Target: any, Prop: any): any {
				const Value = Reflect.get(Target, Prop, Target);
				if (typeof Prop !== "string") return Value;
				if (typeof Value === "function")
					return Wrap(Prefix + "/" + Prop, Value.bind(Target));
				if (Value && typeof Value === "object" && Prop === "promises")
					return WrapBuiltin(Key + "/promises", Value);
				return Value;
			},
		});
		BuiltinCache.set(Loaded, Wrapped);
		return Wrapped;
	};

	const HookRpc = (RPCProtocol: any): void => {
		if (
			!RPCProtocol ||
			!RPCProtocol.prototype ||
			RPCProtocol.prototype.__waterHooked
		)
			return;
		const Original: any = RPCProtocol.prototype._remoteCall;
		if (typeof Original !== "function") return;
		RPCProtocol.prototype._remoteCall = function (
			this: any,
			Proxy: any,
			Method: any,
			Args: any,
		): any {
			const Identifier: any =
				Proxy &&
				(Proxy.identifier
					? Proxy.identifier.value || Proxy.identifier
					: Proxy);
			const Name: string =
				typeof Method === "string"
					? Method
					: (Method && Method.name) || "call";
			const Port: string =
				"ExtHostRpc/" + (Identifier || "RPC") + "/" + Name;
			return Wrap(Port, function (this: any): any {
				return Original.apply(this, arguments);
			}).apply(this, arguments);
		};
		RPCProtocol.prototype.__waterHooked = true;
	};

	const MergeNodeOptions = (Env: any): string => {
		if (!PreloadPath) return Env.NODE_OPTIONS || "";
		const Existing: string = Env.NODE_OPTIONS || "";
		if (Existing.indexOf(PreloadPath) !== -1) return Existing;
		return (Existing + " --require " + JSON.stringify(PreloadPath)).trim();
	};

	const InjectEnv = (Options: any): any => {
		const Next: any = {};
		const Source: any = Options || {};
		Object.keys(Source).forEach((Key: string) => {
			Next[Key] = Source[Key];
		});
		const Env: any = {};
		const SourceEnv: any = Next.env || process.env;
		Object.keys(SourceEnv).forEach((Key: string) => {
			Env[Key] = SourceEnv[Key];
		});
		Env.NODE_OPTIONS = MergeNodeOptions(Env);
		if (!Env.WATER_FLOW && process.env.WATER_FLOW)
			Env.WATER_FLOW = process.env.WATER_FLOW;
		Next.env = Env;
		if (
			PreloadPath &&
			Array.isArray(Next.execArgv) &&
			Next.execArgv.indexOf(PreloadPath) === -1
		) {
			Next.execArgv = Next.execArgv.concat(["--require", PreloadPath]);
		}
		return Next;
	};

	const PatchChildProcess = (ChildProcess: any): any => {
		if (!ChildProcess || ChildProcess.__waterPatched) return ChildProcess;
		const Patch = (Name: string): void => {
			const Original: any = ChildProcess[Name];
			if (typeof Original !== "function") return;
			ChildProcess[Name] = function (this: any): any {
				const Args: any[] = Array.prototype.slice.call(arguments);
				const LooksLikeOptions = (Index: number): boolean => {
					const Value = Args[Index];
					return (
						Value &&
						typeof Value === "object" &&
						!Array.isArray(Value) &&
						!Buffer.isBuffer(Value)
					);
				};
				if (Name === "exec") {
					if (LooksLikeOptions(1)) Args[1] = InjectEnv(Args[1]);
					else if (typeof Args[1] === "function")
						Args.splice(1, 0, InjectEnv({}));
					else Args[1] = InjectEnv(Args[1]);
				} else if (Name === "fork") {
					if (LooksLikeOptions(2)) Args[2] = InjectEnv(Args[2]);
					else if (LooksLikeOptions(1))
						Args.splice(2, 0, InjectEnv({}));
					else Args.push(InjectEnv({}));
				} else if (Name === "execFile") {
					if (LooksLikeOptions(2)) Args[2] = InjectEnv(Args[2]);
					else if (LooksLikeOptions(1))
						Args.splice(2, 0, InjectEnv({}));
					else if (typeof Args[2] === "function")
						Args.splice(2, 0, InjectEnv({}));
					else Args.push(InjectEnv({}));
				} else {
					if (LooksLikeOptions(2)) Args[2] = InjectEnv(Args[2]);
					else if (LooksLikeOptions(1))
						Args.splice(2, 0, InjectEnv({}));
					else Args.push(InjectEnv({}));
				}
				const Wrapped: any = Wrap(
					"Node/child_process/" + Name,
					function (this: any): any {
						return Original.apply(this, Args);
					},
				);
				return Wrapped();
			};
		};
		Patch("spawn");
		Patch("fork");
		Patch("execFile");
		Patch("exec");
		ChildProcess.__waterPatched = true;
		return ChildProcess;
	};

	const OriginalLoad: any = globalThis.__waterOriginalLoad || Module._load;
	globalThis.__waterOriginalLoad = OriginalLoad;
	Module._load = function (Request: any, Parent: any, IsMain: any): any {
		const Loaded: any = OriginalLoad.apply(this, arguments);
		if (Request === "vscode") return WrapVSCode(Loaded, "");
		if (typeof Request === "string") {
			const Key: string = Request.replace(/^node:/, "");
			if (Key === "child_process")
				return WrapBuiltin(Key, PatchChildProcess(Loaded));
			if (Builtins.has(Key)) return WrapBuiltin(Key, Loaded);
		}
		if (Loaded && typeof Loaded === "object" && Loaded.RPCProtocol)
			HookRpc(Loaded.RPCProtocol);
		return Loaded;
	};

	if (typeof process.on === "function") {
		process.on("message", (Message: any): void => {
			if (Message && Message.__water) Push(Message.__water);
		});
	}

	if (
		PreloadPath &&
		Array.isArray(process.execArgv) &&
		process.execArgv.indexOf(PreloadPath) === -1
	) {
		process.execArgv.push("--require", PreloadPath);
	}

	const Drain = (): any[] => Events.splice(0, Events.length);
	const Snapshot = (): any[] => Events.slice();
	const DrainText = (): string => JSON.stringify(Drain());

	globalThis.__waterProbe = {
		MaxDepth,
		MaxEvents,
		PreloadPath,
		Events,
		Wrap,
		Record,
		Drain,
		Snapshot,
		DrainText,
	};
	return globalThis.__waterProbe;
})();
