// Surveyor probe (TypeScript source; compiled by Rest into the addon's Bootstrap).
//
// Thin by design: no file operations, no buffers, no JSON. The addon supplies
// parameters (globalThis.__WaterParams: MaxDepth, MaxEvents, Flow, ProbePath,
// PID) and owns the event store (globalThis.__WaterNative.record / .drain).
// This file only wraps `vscode` (Proxy), Node builtins, RPCProtocol and
// child_process, tracks the call stack (AsyncLocalStorage), records re-entry
// and forwards child events over process.send when an IPC channel exists.

(function (): any {
	if (globalThis.__WaterProbe) return globalThis.__WaterProbe;

	const Module: any = process.getBuiltinModule("node:module");

	const AsyncHooks: any = process.getBuiltinModule("node:async_hooks");

	const Store: any = new AsyncHooks.AsyncLocalStorage();

	const Native: any = globalThis.__WaterNative;

	const Params: any = globalThis.__WaterParams || {
		Flow: "flow",
		MaxDepth: 8,
		MaxEvents: 100000,
		PID: process.pid,
		ProbePath: "",
	};

	const PreloadPath: string = Params.ProbePath || "";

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

	const Text = (Value: any): string => {
		try {
			if (Value === undefined) return "";

			const Raw =
				typeof Value === "string"
					? Value
					: Buffer.isBuffer(Value) || Value instanceof Uint8Array
						? "<bytes:" + Value.byteLength + ">"
						: JSON.stringify(Value);

			if (!Raw) return "";

			return Raw.length > 512 ? Raw.slice(0, 512) : Raw;
		} catch (Error) {
			return "";
		}
	};

	const Canonical = (Port: string): string =>
		Port.replace(/\/+/g, "/").replace(/\/$/, "");

	const Push = (
		Port: string,

		ArgsBytes: number,

		ResultBytes: number,

		DurationMS: number,

		Error: boolean,

		Flow: string,

		Stack: string[],

		PID: number,

		ArgsText: string,

		ResultText: string,
	): void => {
		if (!Native || typeof Native.record !== "function") return;

		try {
			Native.record(
				Port,

				ArgsBytes,

				ResultBytes,

				DurationMS,

				Error,

				Flow,

				Stack,

				PID,

				ArgsText,

				ResultText,
			);
		} catch (Error) {}
	};

	const Ingest = (Message: any): void => {
		if (Message && Message.__Water) {
			const Row: any[] = Message.__Water;

			Push(
				Row[0],

				Row[1],

				Row[2],

				Row[3],

				Row[4],

				Row[5],

				Row[6],

				Row[7],

				Row[8] || "",

				Row[9] || "",
			);
		}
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
		Port = Canonical(Port);

		const ArgsBytes = SizeOf(Args);

		const ResultBytes = SizeOf(Result);

		const DurationMS = Math.max(0, Math.round(Ms));

		const Failed = !!Error;

		const EffectiveFlow = Flow || Params.Flow || "flow";

		const EffectiveStack = Array.isArray(Stack) ? Stack.slice() : [];

		const ArgsText = Text(Args);

		const ResultText = Text(Result);

		Push(
			Port,

			ArgsBytes,

			ResultBytes,

			DurationMS,

			Failed,

			EffectiveFlow,

			EffectiveStack,

			Params.PID,

			ArgsText,

			ResultText,
		);

		if (typeof process.send === "function") {
			try {
				process.send({
					__Water: [
						Port,
						ArgsBytes,
						ResultBytes,
						DurationMS,
						Failed,
						EffectiveFlow,
						EffectiveStack,
						Params.PID,
						ArgsText,
						ResultText,
					],
				});
			} catch (Error) {}
		}
	};

	const Wrap = (Port: string, Fn: (...Args: any[]) => any): any => {
		const Surface = Canonical(Port);

		const Wrapped = function (this: any, ...Args: any[]): any {
			const Current: any = Store.getStore();

			const ParentStack: string[] = Current ? Current.Stack : [];

			const Flow: string = Current ? Current.Flow : Params.Flow || "flow";

			const Start: any = process.hrtime.bigint();

			if (
				ParentStack.includes(Port) ||
				ParentStack.length >= Params.MaxDepth
			) {
				Record(Port, Args, undefined, 0, false, ParentStack, Flow);

				return Store.run({ Flow: Flow, Stack: ParentStack }, () =>
					Fn.apply(this, Args),
				);
			}

			try {
				const Result: any = Store.run(
					{ Flow: Flow, Stack: ParentStack.concat([Port]) },

					() => Fn.apply(this, Args),
				);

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

		Object.defineProperty(Wrapped, "name", { value: "Water:" + Surface });

		Object.defineProperty(Wrapped, "__WaterSurface", {
			value: Surface,
			enumerable: false,
		});

		return Wrapped;
	};

	const Proxies = new WeakMap();

	const WrapVSCode = (API: any, Prefix: string): any => {
		if (!API || (typeof API !== "object" && typeof API !== "function"))
			return API;

		if (Proxies.has(API)) return Proxies.get(API);

		const Wrapped = new Proxy(API, {
			get(Target: any, Prop: any): any {
				const Value = Reflect.get(Target, Prop, Target);

				if (typeof Prop !== "string") return Value;

				const NextPrefix: string = Prefix ? Prefix + "/" + Prop : Prop;

				if (typeof Value === "function")
					return Wrap("VSCodeAPI/" + NextPrefix, Value.bind(Target));

				if (Value && typeof Value === "object")
					return WrapVSCode(Value, NextPrefix);

				return Value;
			},
		});

		Proxies.set(API, Wrapped);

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
			RPCProtocol.prototype.__WaterHooked
		)
			return;

		const OriginalGetProxy = RPCProtocol.prototype.getProxy;

		const OriginalRemote = RPCProtocol.prototype._remoteCall;

		const Side = (Identifier: any): string => {
			if (!Identifier) return "RPC";

			const Value =
				Identifier.sid ||
				Identifier.identifier ||
				(Identifier.identifier && Identifier.identifier.value) ||
				Identifier.id ||
				Identifier;

			return typeof Value === "string" ? Value : String(Value);
		};

		if (typeof OriginalGetProxy === "function") {
			RPCProtocol.prototype.getProxy = function (
				this: any,
				Identifier: any,
			): any {
				const Source = OriginalGetProxy.call(this, Identifier);

				if (!Source || typeof Source !== "object") return Source;

				const Sid = Side(Identifier);

				if (!this.__WaterRpcSides) {
					this.__WaterRpcSides = new Map();
				}

				this.__WaterRpcSides.set(Sid, true);

				if (typeof this.__WaterRpcProxies === "undefined") {
					this.__WaterRpcProxies = new WeakMap();
				}

				const Cached = this.__WaterRpcProxies.get(Source);

				if (Cached) return Cached;

				const Wrapped = new globalThis.Proxy(Source, {
					get(Target: any, Prop: any): any {
						const Value = Reflect.get(Target, Prop, Target);

						if (typeof Prop !== "string") return Value;

						if (typeof Value === "function") {
							const Surface =
								"ExtHostRPC/" + Sid + "/" + Prop;

							return Wrap(Surface, Value.bind(Target));
						}

						return Value;
					},
				});

				this.__WaterRpcProxies.set(Source, Wrapped);

				return Wrapped;
			};
		}

		if (typeof OriginalRemote === "function") {
			RPCProtocol.prototype._remoteCall = function (
				this: any,

				Proxy: any,

				Method: any,

				Args: any,
			): any {
				const Sid =
					typeof Proxy === "string"
						? Proxy
						: Side(Proxy);

				return Wrap(
					"ExtHostRPC/" +
						Sid +
						"/" +
						(typeof Method === "string"
							? Method
							: (Method && Method.name) || "call"),

					function (this: any): any {
						return OriginalRemote.apply(this, arguments);
					},
				).apply(this, arguments);
			};
		}

		RPCProtocol.prototype.__WaterHooked = true;
	};

	const MergeNodeOptions = (Env: any): string => {
		if (!PreloadPath) return Env.NODE_OPTIONS || "";

		const Existing: string = Env.NODE_OPTIONS || "";

		if (Existing.indexOf(PreloadPath) !== -1) return Existing;

		return (
			Existing +
			" --preserve-symlinks --require " +
			JSON.stringify(PreloadPath)
		).trim();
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

		if (!Env.WATER_FLOW && Params.Flow) Env.WATER_FLOW = Params.Flow;

		try {
			if (Native && typeof Native.armed === "function" && Native.armed())
				Env.WATER_ARMED = "1";
			else delete Env.WATER_ARMED;
		} catch (Error) {}

		Next.env = Env;

		const Filtered = (
			Array.isArray(Next.execArgv)
				? Next.execArgv
				: Array.isArray(process.execArgv)
					? process.execArgv
					: []
		).filter((Arg: string) => !Arg.startsWith("--inspect"));

		if (PreloadPath && Filtered.indexOf(PreloadPath) === -1) {
			Next.execArgv = Filtered.concat([
				"--preserve-symlinks",

				"--require",

				PreloadPath,
			]);
		} else {
			Next.execArgv = Filtered;
		}

		return Next;
	};

	const PatchChildProcess = (ChildProcess: any): any => {
		if (!ChildProcess || ChildProcess.__WaterPatched) return ChildProcess;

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

				const Result: any = Wrap(
					"Node/child_process/" + Name,

					function (this: any): any {
						return Original.apply(this, Args);
					},
				)();

				if (Result && typeof Result.on === "function") {
					try {
						Result.on("message", Ingest);
					} catch (Error) {}
				}

				return Result;
			};
		};

		Patch("spawn");

		Patch("fork");

		Patch("execFile");

		Patch("exec");

		ChildProcess.__WaterPatched = true;

		return ChildProcess;
	};

	const OriginalLoad: any = globalThis.__WaterOriginalLoad || Module._load;

	globalThis.__WaterOriginalLoad = OriginalLoad;

	Module._load = function (Request: any, Parent: any, IsMain: any): any {
		const Loaded: any = OriginalLoad.apply(this, arguments);

		if (Request === "vscode") return WrapVSCode(Loaded, "");

		if (typeof Request === "string") {
			const Key: string = Request.replace(/^node:/, "");

			if (Key === "child_process")
				return WrapBuiltin(Key, PatchChildProcess(Loaded));

			if (Builtins.has(Key)) return WrapBuiltin(Key, Loaded);
		}

		if (Loaded && typeof Loaded === "object") {
			if (Loaded.RPCProtocol) HookRpc(Loaded.RPCProtocol);

			if (Loaded.default && Loaded.default.RPCProtocol)
				HookRpc(Loaded.default.RPCProtocol);
		}

		return Loaded;
	};

	if (typeof process.on === "function") {
		process.on("message", Ingest);
	}

	if (
		PreloadPath &&
		Array.isArray(process.execArgv) &&
		process.execArgv.indexOf(PreloadPath) === -1
	) {
		process.execArgv.push("--preserve-symlinks", "--require", PreloadPath);
	}

	globalThis.__WaterProbe = {
		Native: Native,
		Params: Params,
		Record: Record,
		Wrap: Wrap,
	};

	return globalThis.__WaterProbe;
})();
