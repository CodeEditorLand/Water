/**
 * # Water/Extension/Test/Probe/Child: child process for cross-process flow propagation
 *
 * @module Water/Extension/Test/Probe/Child
 *
 * ## Contract
 *
 * - Calls wrapped Node builtins (`fs.readFileSync`, `os.platform`) so the
 *   preloaded probe records child events under the inherited `WATER_FLOW`.
 * - Sends a completion marker over IPC after the probe's forwarded `__Water`
 *   rows, then disconnects so the parent can reap the child.
 *
 * ## Limits
 *
 * - Test harness only; it does not load `probe.node` or a real VS Code host.
 */
(function (): void {
	const Fs: any = require("node:fs");

	const Os: any = require("node:os");

	try {
		Fs.readFileSync(__filename, "utf8");

		Os.platform();
	} catch (Error) {}

	if (typeof process.send === "function") {
		try {
			process.send({ __WaterProbeChild: true }, () => {
				try {
					process.disconnect();
				} catch (Error) {}
			});
		} catch (Error) {}
	}
})();
