/**
 * # Water/Extension/Test/Probe/Preload: child preload for the probe test
 *
 * @module Water/Extension/Test/Probe/Preload
 *
 * ## Contract
 *
 * - Loaded through `--require` in the forked child: installs a recording
 *   `__WaterNative` and `__WaterParams` (`Flow` from `WATER_FLOW`, `PID` from
 *   `process.pid`, `ProbePath` from `WATER_PRELOAD_PATH`), then evaluates the
 *   compiled probe at `WATER_PROBE_JS` in the current context.
 * - `MUST` leave the probe's `process.send` hook intact so the child flow id
 *   and PID reach the parent recorder over IPC.
 *
 * ## Limits
 *
 * - Test harness only; it does not load `probe.node` or a real VS Code host.
 * - Returns silently when `WATER_PROBE_JS` is empty.
 */
(function (): void {
	const Fs: any = process.getBuiltinModule("node:fs");

	const Vm: any = process.getBuiltinModule("node:vm");

	const ProbePath: string = process.env.WATER_PROBE_JS || "";

	if (!ProbePath) return;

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

	(globalThis as any).__WaterNative = Native;

	(globalThis as any).__WaterParams = {
		Flow: process.env.WATER_FLOW || "flow/child",

		MaxDepth: 8,

		MaxEvents: 100000,

		PID: process.pid,

		ProbePath: process.env.WATER_PRELOAD_PATH || "",
	};

	Vm.runInThisContext(Fs.readFileSync(ProbePath, "utf8"), {
		filename: "Probe.js",
	});
})();
