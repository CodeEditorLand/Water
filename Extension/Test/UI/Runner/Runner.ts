/**
 * # Water/Extension/Test/UI/Runner: drives the compiled extension UI driver
 *
 * @module Water/Extension/Test/UI/Runner
 *
 * ## Contract
 *
 * - Requires the compiled `extension.js` at `process.argv[2]`, calls
 *   `__WaterLoadUIScenarios()` and `__WaterUIDrive(Native)` against a recording
 *   `Native.record`, and prints `{loaded, steps, commands, events}` as JSON.
 * - `MUST` suppress the extension's `[WaterUI]` log while driving so stdout is
 *   exactly one JSON document.
 *
 * ## Limits
 *
 * - Test harness only; it uses the `vscode` stub installed beside the
 *   extension and never loads a real VS Code host.
 */

const Module: any = process.getBuiltinModule("node:module");

const ExtensionPath: string = process.argv[2] || "";

const Extension: any = Module.createRequire(ExtensionPath)(ExtensionPath);

const Events: any[] = [];

const Native: any = {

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
	): void {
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

(async () => {
	const Loaded: any[] = Extension.__WaterLoadUIScenarios();

	const Log: any = console.log;

	console.log = () => {};

	let Steps: string[] = [];

	try {
		Steps = await Extension.__WaterUIDrive(Native);
	} finally {
		console.log = Log;
	}

	const Commands: string[] = (globalThis as any).__WaterUICommands || [];

	console.log(
		JSON.stringify({
			commands: Commands,

			events: Events,

			loaded: Loaded,

			steps: Steps,
		}),
	);
})().catch((Error: any) => {
	console.error(String(Error));

	process.exit(1);
});
