/**
 * # Water/Extension/Test/Probe/Runner: exercises Probe.ts renderer, RPC,
 * MessagePort and child-process flow propagation in Node.
 *
 * @module Water/Extension/Test/Probe/Runner
 *
 * ## Contract
 *
 * - Evaluates the compiled `Probe.ts` bootstrap against a recording
 *   `__WaterNative` and fake `vscode`/RPC modules, drives one call per surface
 *   family, forks a child through the wrapped `child_process.fork` and prints
 *   `{ events, pid }` as JSON.
 * - `MUST` propagate the active `Flow` to nested renderer/RPC calls and to
 *   the child process through the injected environment and IPC forwarding.
 *
 * ## Limits
 *
 * - Test harness only; it does not load `probe.node` or a real VS Code host.
 */

const Module: any = process.getBuiltinModule("node:module");

const Vm: any = process.getBuiltinModule("node:vm");

const Fs: any = process.getBuiltinModule("node:fs");

const ProbePath: string = process.argv[2] || "";

const PreloadPath: string = process.argv[3] || "";

const ChildPath: string = process.argv[4] || "";

const Events: any[] = [];

const Native: any = {

	armed() {
		return true;
	},

	arm(_Mode: boolean) {},

	drain() {
		return JSON.stringify(Events);
	},

	record(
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
	) {
		Events.push({
			ArgsBytes,
			ArgsText,
			DurationMS,
			Error,
			Flow,
			PID,
			Port,
			ResultBytes,
			ResultText,
			Stack,
		});
	},
};

class FakeRPCProtocol {

	getProxy(Identifier: any): any {
		const Sid: string =
			Identifier && Identifier.sid ? String(Identifier.sid) : "RPC";

		return {
			ping(Value: string): string {
				return "pong:" + Value;
			},
		};
	}

	_remoteCall(_Proxy: any, Method: any, _Args: any): any {
		return "remote:" + String(Method);
	}
}

const RpcModule: any = { RPCProtocol: FakeRPCProtocol };

const VSCodeStub: any = {

	commands: {
		executeCommand(Name: string): string {
			const Rpc: any = (globalThis as any).__TestRpc;

			if (Rpc && typeof Rpc.ping === "function") Rpc.ping("nested");

			return "ran:" + Name;
		},
	},

	window: {
		showInformationMessage(Text: string): string {
			return "shown:" + Text;
		},
	},
};

(globalThis as any).__WaterNative = Native;

(globalThis as any).__WaterParams = {

	Flow: "flow/render",

	MaxDepth: 8,

	MaxEvents: 100000,

	PID: process.pid,

	ProbePath: PreloadPath,
};

const RealLoad: any = Module._load;

(globalThis as any).__WaterOriginalLoad = function (
	Request: any,

	Parent: any,

	IsMain: any,
): any {

	if (Request === "vscode") return VSCodeStub;

	if (Request === "fake-rpc") return RpcModule;

	return RealLoad.apply(this, arguments);
};

if (ProbePath) {

	Vm.runInThisContext(Fs.readFileSync(ProbePath, "utf8"), {
		filename: "Probe.js",
	});
}

(async () => {
	const VSCode: any = require("vscode");

	VSCode.window.showInformationMessage("hello");

	const RpcMod: any = require("fake-rpc");

	const Protocol: any = new RpcMod.RPCProtocol();

	const ProxyObj: any = Protocol.getProxy({ sid: "ExtHostCommands" });

	(globalThis as any).__TestRpc = ProxyObj;

	ProxyObj.ping("direct");

	Protocol._remoteCall("MainThreadWindow", "notify", []);

	VSCode.commands.executeCommand("waterProbe.find");

	const Channel: any = new (globalThis as any).MessageChannel();

	Channel.port1.postMessage("hello-port");

	Channel.port1.close();

	Channel.port2.close();

	const Params: any = (globalThis as any).__WaterParams;

	Params.Flow = "flow/child";

	process.env.WATER_PROBE_JS = ProbePath;

	process.env.WATER_PRELOAD_PATH = PreloadPath;

	const Cp: any = require("node:child_process");

	const Child: any = Cp.fork(ChildPath, [], {
		stdio: ["ignore", "ignore", "ignore", "ipc"],
	});

	await new Promise((Resolve: any) => {
		let Done = false;

		const Finish = () => {
			if (Done) return;

			Done = true;

			try {
				Child.disconnect();
			} catch (Error) {}

			try {
				if (typeof Child.unref === "function") Child.unref();
			} catch (Error) {}

			Resolve();
		};

		Child.on("message", (Message: any) => {
			if (Message && Message.__WaterProbeChild) Finish();
		});

		Child.on("exit", Finish);
	});

	console.log(JSON.stringify({ events: Events, pid: process.pid }));
})().catch((Error: any) => {
	console.error(String(Error));

	process.exit(1);
});
