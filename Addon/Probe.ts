/**
 * # Water/Addon/Probe.ts: surveyor probe that wraps VS Code and Node surfaces to record calls
 *
 * @module Water/Probe
 *
 * ## Contract
 *
 * - The IIFE returns `globalThis.__WaterProbe` with `Native`, `Params`, `Record` and `Wrap`.
 * - `MUST` be idempotent: a second evaluation returns the existing `globalThis.__WaterProbe`.
 * - Reads `globalThis.__WaterParams` (`MaxDepth`, `MaxEvents`, `Flow`, `ProbePath`, `PID`) and records events through `globalThis.__WaterNative.record`.
 * - Wraps `vscode` (Proxy), selected Node builtins in place (plus `syncBuiltinESMExports` so ESM imports see the wrappers), `child_process` methods, `MessagePort.prototype.postMessage` and `RPCProtocol` (CJS load plus an ESM loader hook); tracks the call stack with `AsyncLocalStorage`, records re-entry and forwards child events over `process.send` when an IPC channel exists.
 * - `getProxy` records each proxy's string `sid` by runtime `nid`; `_remoteCall` records the string `sid` when that mapping is known (falling back to the runtime id), so RPC events normalize by exact proxy identifier instead of a numeric id.
 * - When `Params.Hook` lists `libuv`, also wraps Node native bindings (`process.binding('fs')`, `spawn_sync`, `process_wrap`, `pipe_wrap`, `tcp_wrap`) as `Libuv/<binding>/<method>` and records one bounded libuv handle snapshot through `__WaterNative.uv_snapshot`.
 * - `MUST NOT` throw from a wrapped call or a record failure; recording errors are swallowed.
 *
 * ## Limits
 *
 * - Does not own the event store; `__WaterNative` owns `record` and `armed`.
 * - Does not enforce `MaxEvents`; the native store owns event limits.
 * - Does not interpose libuv C functions; `Libuv/*` rows come from Node native-binding calls and the addon handle snapshot, and deep C++ hooks need `Node/Patch/Native.patch`.
 * - Does not write files or persist anything; text samples are truncated to 512 characters.
 * - Uses `Buffer`/`JSON.stringify` only to size and sample values.
 */
(function (): any {
	if (globalThis.__WaterProbe) return globalThis.__WaterProbe;

	const Module: any = process.getBuiltinModule("node:module");

	const Path: any = process.getBuiltinModule("node:path");

	const Store: any = new (
		process.getBuiltinModule("node:async_hooks") satisfies any
	).AsyncLocalStorage();

	const Native: any = globalThis.__WaterNative;

	const Params: any = globalThis.__WaterParams || {
		Flow: "flow",
		MaxDepth: 8,
		MaxEvents: 100000,
		PID: process.pid,
		ProbePath: "",
	};

	const PreloadPath: string = Params.ProbePath || "";

	/** Byte size estimate of a recorded argument or result. */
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

	/** Bounded text sample (512 chars) of a recorded argument or result. */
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

	/** Normalise a surface name to forward slashes without a trailing slash. */
	const Canonical = (Port: string): string =>
		Port.replace(/\/+/g, "/").replace(/\/$/, "");

	/** Forward one event row to the native recorder, swallowing failures. */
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

	/** Ingest a `__Water` row received over the process IPC channel. */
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

	/** Record one completed call and forward it to the parent process when IPC exists. */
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

	/** Wrap one function so calls are timed, recorded and guarded against re-entry. */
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
			enumerable: false,
			value: Surface,
		});

		return Wrapped;
	};

	const Proxies = new WeakMap();

	const Ports = new WeakSet();

	/** Patch `MessagePort.prototype.postMessage` so port traffic is recorded. */
	const PatchMessagePort = (MessagePort: any): void => {
		if (
			!MessagePort ||
			!MessagePort.prototype ||
			Ports.has(MessagePort) ||
			MessagePort.prototype.__WaterPortPatched
		)

			return;

		const Original = MessagePort.prototype.postMessage;

		if (typeof Original === "function") {
			MessagePort.prototype.postMessage = Wrap(
				"MessagePort/postMessage",

				Original,
			);
		}

		try {
			Object.defineProperty(MessagePort.prototype, "__WaterPortPatched", {
				enumerable: false,
				value: true,
			});
		} catch (Error) {}

		Ports.add(MessagePort);
	};

	/** Recursively proxy a VS Code API object so each method is wrapped. */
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

	const PatchedModules = new WeakSet();

	/** True when a function looks like a class constructor with prototype methods. */
	const IsClass = (Value: any): boolean => {
		try {
			if (typeof Value !== "function" || !Value.prototype) return false;

			return Reflect.ownKeys(Value.prototype).length > 1;
		} catch (Error) {
			return true;
		}
	};

	/** Patch one Node builtin module in place so CJS and ESM see the wrappers. */
	const PatchBuiltin = (Key: string, Loaded: any): any => {
		if (
			!Loaded ||
			(typeof Loaded !== "object" && typeof Loaded !== "function")
		)

			return Loaded;

		if (PatchedModules.has(Loaded)) return Loaded;

		PatchedModules.add(Loaded);

		const Prefix: string = "Node/" + Key;

		Object.keys(Loaded).forEach((Prop: string) => {
			let Value: any;

			try {
				Value = Loaded[Prop];
			} catch (Error) {
				return;
			}

			if (typeof Value !== "function" || Value.__WaterSurface) return;

			if (IsClass(Value)) return;

			const Descriptor = Object.getOwnPropertyDescriptor(Loaded, Prop);

			if (!Descriptor || (!Descriptor.writable && !Descriptor.set))

				return;

			const Wrapped = Wrap(Prefix + "/" + Prop, Value.bind(Loaded));

			try {
				Object.defineProperty(Loaded, Prop, {
					configurable: Descriptor.configurable !== false,
					enumerable: Descriptor.enumerable !== false,
					value: Wrapped,
					writable: true,
				});
			} catch (Error) {}
		});

		if (
			Key === "fs" &&
			Loaded.promises &&
			typeof Loaded.promises === "object"
		)

			PatchBuiltin("fs/promises", Loaded.promises);

		return Loaded;
	};

	/** Resync builtin ESM named exports after in-place builtin patches. */
	const SyncESM = (): void => {
		if (Module && typeof Module.syncBuiltinESMExports === "function") {
			try {
				Module.syncBuiltinESMExports();
			} catch (Error) {}
		}
	};

	/** True when the `libuv` hook family is listed in the probe parameters. */
	const LibuvEnabled = (): boolean =>
		Array.isArray(Params.Hook) && Params.Hook.indexOf("libuv") !== -1;

	const PatchedBindings = new WeakSet();

	const PatchedClasses = new WeakSet();

	/** Patch selected methods of one Node native binding in place. */
	const PatchBinding = (ID: string, Methods: string[]): void => {
		if (typeof process.binding !== "function") return;

		let Loaded: any;

		try {
			Loaded = process.binding(ID);
		} catch (Error) {
			return;
		}

		if (
			!Loaded ||
			typeof Loaded !== "object" ||
			PatchedBindings.has(Loaded)
		)

			return;

		PatchedBindings.add(Loaded);

		Methods.forEach((Prop: string) => {
			let Value: any;

			try {
				Value = Loaded[Prop];
			} catch (Error) {
				return;
			}

			if (typeof Value !== "function" || Value.__WaterSurface) return;

			const Descriptor = Object.getOwnPropertyDescriptor(Loaded, Prop);

			if (!Descriptor || (!Descriptor.writable && !Descriptor.set))

				return;

			const Wrapped = Wrap(
				"Libuv/" + ID + "/" + Prop,

				Value.bind(Loaded),
			);

			try {
				Object.defineProperty(Loaded, Prop, {
					configurable: Descriptor.configurable !== false,
					enumerable: Descriptor.enumerable !== false,
					value: Wrapped,
					writable: true,
				});
			} catch (Error) {}
		});
	};

	/** Patch selected prototype methods of one Node native binding class. */
	const PatchClass = (ID: string, Name: string, Methods: string[]): void => {
		if (typeof process.binding !== "function") return;

		let Loaded: any;

		try {
			Loaded = process.binding(ID);
		} catch (Error) {
			return;
		}

		const Class = Loaded && Loaded[Name];

		if (!Class || !Class.prototype || PatchedClasses.has(Class)) return;

		PatchedClasses.add(Class);

		Methods.forEach((Prop: string) => {
			const Descriptor = Object.getOwnPropertyDescriptor(
				Class.prototype,

				Prop,
			);

			if (
				!Descriptor ||
				typeof Descriptor.value !== "function" ||
				Descriptor.value.__WaterSurface
			)

				return;

			if (!Descriptor.writable && !Descriptor.set) return;

			const Wrapped = Wrap(
				"Libuv/" + ID + "/" + Name + "/" + Prop,

				Descriptor.value,
			);

			try {
				Object.defineProperty(Class.prototype, Prop, {
					configurable: Descriptor.configurable !== false,
					enumerable: Descriptor.enumerable !== false,
					value: Wrapped,
					writable: true,
				});
			} catch (Error) {}
		});
	};

	/** Patch the bounded set of native bindings that back libuv fs/spawn/pipe. */
	const PatchNativeBindings = (): void => {
		PatchBinding("fs", [
			"open",

			"openFileHandle",

			"readFileUtf8",

			"read",

			"readBuffers",

			"writeBuffer",

			"writeBuffers",

			"writeString",

			"writeFileUtf8",

			"close",

			"stat",

			"lstat",

			"fstat",

			"rename",

			"unlink",

			"mkdir",

			"rmdir",

			"readdir",

			"realpath",

			"access",

			"copyFile",

			"chmod",

			"fchmod",

			"chown",

			"fchown",

			"utimes",

			"futimes",

			"link",

			"symlink",

			"readlink",

			"mkdtemp",

			"mkstemp",

			"rmSync",

			"existsSync",

			"getFormatOfExtensionlessFile",

			"internalModuleStat",
		]);

		PatchBinding("spawn_sync", ["spawn"]);

		PatchClass("process_wrap", "Process", ["spawn", "kill"]);

		PatchClass("pipe_wrap", "Pipe", ["open", "bind", "listen", "connect"]);

		PatchClass("tcp_wrap", "TCP", [
			"connect",

			"connect6",

			"bind",

			"bind6",

			"listen",

			"open",
		]);
	};

	/** Patch `RPCProtocol` proxies and remote calls so extension RPC is recorded. */
	const HookRPC = (RPCProtocol: any): void => {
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

				if (!this.__WaterRpcSidesById) {
					this.__WaterRpcSidesById = new Map();
				}

				if (Identifier && typeof Identifier.nid === "number") {
					this.__WaterRpcSidesById.set(Identifier.nid, Sid);
				}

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
							return Wrap(
								"ExtHostRPC/" + Sid + "/" + Prop,

								Value.bind(Target),
							);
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
				const Mapped =
					this.__WaterRpcSidesById &&
					typeof Proxy === "number" &&
					this.__WaterRpcSidesById.get(Proxy);

				return Wrap(
					"ExtHostRPC/" +
						(Mapped ||
							(typeof Proxy === "string" ? Proxy : Side(Proxy))) +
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

	/** Install synchronous ESM loader hooks so ESM-loaded `RPCProtocol` is hooked. */
	const RegisterESM = (): void => {
		if ((globalThis as any).__WaterESMHooks) return;

		if (!Module || typeof Module.registerHooks !== "function") return;

		(globalThis as any).__WaterESMHooks = true;

		(globalThis as any).__WaterHookRpc = (RPCProtocol: any): void => {
			if (RPCProtocol) HookRPC(RPCProtocol);
		};

		try {
			Module.registerHooks({
				load(URL: string, Context: any, NextLoad: any): any {
					const Result: any = NextLoad(URL, Context);

					try {
						if (
							!Result ||
							Result.format === "builtin" ||
							!Result.source ||
							typeof URL !== "string" ||
							!/(^|\/)rpcProtocol\.js(?:\?|$)/.test(URL)
						)

							return Result;

						const Source =
							typeof Result.source === "string"
								? Result.source
								: Buffer.from(Result.source).toString("utf8");

						if (!/\bclass\s+RPCProtocol\b/.test(Source))

							return Result;

						return {
							...Result,
							shortCircuit: true,
							source:
								Source +
								'\n;if (typeof globalThis.__WaterHookRpc === "function" && typeof RPCProtocol !== "undefined") globalThis.__WaterHookRpc(RPCProtocol);\n',
						};
					} catch (Error) {
						return Result;
					}
				},
			});
		} catch (Error) {}
	};

	/** Append the preload require flags to `NODE_OPTIONS` once. */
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

	/** Clone child-process options with the probe env and preload `execArgv`. */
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

		const Given = Array.isArray(Next.execArgv);

		const SourceArgs = Given
			? Next.execArgv
			: Array.isArray(process.execArgv)

				? process.execArgv
				: [];

		const Filtered = Given
			? SourceArgs.slice()

			: SourceArgs.filter((Arg: string) => !Arg.startsWith("--inspect"));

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

	/** Wrap `spawn`/`fork`/`execFile`/`exec` to inject the probe into child processes. */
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

				const Result: any = Original.apply(this, Args);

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

	/** Patch every configured builtin up front and resync ESM exports. */
	const PatchBuiltins = (): void => {
		Builtins.forEach((Key: string) => {
			let Loaded: any;

			try {
				Loaded = process.getBuiltinModule("node:" + Key);
			} catch (Error) {
				Loaded = undefined;
			}

			if (!Loaded) return;

			if (Key === "child_process") Loaded = PatchChildProcess(Loaded);

			if (Key === "worker_threads") PatchMessagePort(Loaded.MessagePort);

			PatchBuiltin(Key, Loaded);
		});

		SyncESM();
	};

	const OriginalLoad: any = globalThis.__WaterOriginalLoad || Module._load;

	globalThis.__WaterOriginalLoad = OriginalLoad;

	Module._load = function (Request: any, Parent: any, IsMain: any): any {
		const Loaded: any = OriginalLoad.apply(this, arguments);

		if (Request === "vscode") return WrapVSCode(Loaded, "");

		if (typeof Request === "string") {
			const Key: string = Request.replace(/^node:/, "");

			if (Key === "child_process") {
				const Patched = PatchBuiltin(
					Key,

					PatchChildProcess(Loaded),
				);

				SyncESM();

				return Patched;
			}

			if (Key === "worker_threads") {
				PatchMessagePort(Loaded.MessagePort);

				const Patched = PatchBuiltin(Key, Loaded);

				SyncESM();

				return Patched;
			}

			if (Builtins.has(Key)) {
				const Patched = PatchBuiltin(Key, Loaded);

				SyncESM();

				return Patched;
			}
		}

		if (Loaded && typeof Loaded === "object") {
			if (Loaded.RPCProtocol) HookRPC(Loaded.RPCProtocol);

			if (Loaded.default && Loaded.default.RPCProtocol)

				HookRPC(Loaded.default.RPCProtocol);
		}

		return Loaded;
	};

	/**
	 * Resolve and synchronously require an already-evaluated ESM `rpcProtocol.js`
	 * from the process entry (`out/bootstrap-fork.js`, `out/server-main.js` or
	 * root `serve.js`) so the existing `Module._load` wrapper hooks its
	 * `RPCProtocol` class after the extension host has loaded it.
	 */
	const RequireLoadedRPC = (): void => {
		const Entry: string =
			Array.isArray(process.argv) && typeof process.argv[1] === "string"
				? process.argv[1]
				: "";

		if (
			!Entry ||
			!Module ||
			typeof Module.createRequire !== "function" ||
			!Path ||
			typeof Path.resolve !== "function"
		)

			return;

		let Base: string;

		let Resolved: string;

		try {
			Resolved = Path.resolve(Entry);

			Base = Path.dirname(Resolved);
		} catch (Error) {
			return;
		}

		let Require: any;

		try {
			Require = Module.createRequire(Resolved);
		} catch (Error) {
			return;
		}

		const Candidates: string[] = [
			Path.join(
				Base,

				"vs",

				"workbench",

				"services",

				"extensions",

				"common",

				"rpcProtocol.js",
			),

			Path.join(
				Base,

				"out",

				"vs",

				"workbench",

				"services",

				"extensions",

				"common",

				"rpcProtocol.js",
			),
		];

		for (const Candidate of Candidates) {
			try {
				const Loaded: any = Require(Candidate);

				if (Loaded && typeof Loaded === "object") {
					if (Loaded.RPCProtocol) HookRPC(Loaded.RPCProtocol);

					if (Loaded.default && Loaded.default.RPCProtocol)

						HookRPC(Loaded.default.RPCProtocol);
				}

				return;
			} catch (Error) {}
		}
	};

	RequireLoadedRPC();

	/** Record one bounded libuv handle snapshot through the addon. */
	const Snapshot = (): number => {
		try {
			if (Native && typeof Native.uv_snapshot === "function")

				return Native.uv_snapshot();
		} catch (Error) {}

		return 0;
	};

	PatchMessagePort((globalThis as any).MessagePort);

	PatchBuiltins();

	if (LibuvEnabled()) {
		PatchNativeBindings();

		Snapshot();
	}

	RegisterESM();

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
		Snapshot: Snapshot,
		Wrap: Wrap,
	};

	return globalThis.__WaterProbe;
})();
