// Surveyor probe (TypeScript source; compiled by Rest into the addon's Bootstrap).
//
// Thin by design: no file operations, no buffers, no JSON. The addon supplies
// parameters (globalThis.__WaterParams: MaxDepth, MaxEvents, Flow, ProbePath,
// Pid) and owns the event store (globalThis.__WaterNative.record / .drain).
// This file only wraps `vscode` (Proxy), Node builtins, RPCProtocol and
// child_process, tracks the call stack (AsyncLocalStorage), records re-entry
// and forwards child events over process.send when an IPC channel exists.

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
	if (globalThis.__WaterProbe) return globalThis.__WaterProbe;

	const Module: any = process.getBuiltinModule("node:module");

	const AsyncHooks: any = process.getBuiltinModule("node:async_hooks");

	const Store: any = new AsyncHooks.AsyncLocalStorage();

	const Native: any = globalThis.__WaterNative;

	const Params: any = globalThis.__WaterParams || {
		MaxDepth: 8,
		MaxEvents: 100000,
		Flow: "flow",
		ProbePath: "",
		Pid: process.pid,
	};

	const MaxDepth: number = Params.MaxDepth;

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

	const Push = (
		Port: string,
		ArgsBytes: number,
		ResultBytes: number,
		DurationMS: number,
		Error: boolean,
		Flow: string,
		Stack: string[],
		Pid: number,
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
				Pid,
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
		const ArgsBytes = SizeOf(Args);

		const ResultBytes = SizeOf(Result);

		const DurationMS = Math.max(0, Math.round(Ms));

		const Failed = !!Error;

		const EffectiveFlow = Flow || Params.Flow || "flow";

		const EffectiveStack = Array.isArray(Stack) ? Stack.slice() : [];

		Push(
			Port,
			ArgsBytes,
			ResultBytes,
			DurationMS,
			Failed,
			EffectiveFlow,
			EffectiveStack,
			Params.Pid,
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
						Params.Pid,
					],
				});
			} catch (Error) {}
		}
	};

	const Wrap = (Port: string, Fn: (...Args: any[]) => any): any => {
		const Wrapped = function (this: any, ...Args: any[]): any {
			const Current: any = Store.getStore();

			const ParentStack: string[] = Current ? Current.Stack : [];

			const Flow: string = Current ? Current.Flow : Params.Flow || "flow";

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

		Object.defineProperty(Wrapped, "name", { value: "Water:" + Port });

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
			RPCProtocol.prototype.__WaterHooked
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
			if (Native && typeof Native.armed === 'function' && Native.armed()) Env.WATER_ARMED = '1';
			else delete Env.WATER_ARMED;
		} catch (Error) {}

		Next.env = Env;

		const BaseArgv = Array.isArray(Next.execArgv) ? Next.execArgv : (Array.isArray(process.execArgv) ? process.execArgv : []);
		const Filtered = BaseArgv.filter((Arg: string) => !Arg.startsWith("--inspect"));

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

				const Wrapped: any = Wrap(
					"Node/child_process/" + Name,
					function (this: any): any {
						return Original.apply(this, Args);
					},
				);

				const Result: any = Wrapped();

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

		if (Loaded && typeof Loaded === "object" && Loaded.RPCProtocol)
			HookRpc(Loaded.RPCProtocol);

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
		Params: Params,
		Native: Native,
		Wrap: Wrap,
		Record: Record,
	};

	return globalThis.__WaterProbe;
})();
