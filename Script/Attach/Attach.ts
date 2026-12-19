/**
 * # Water/Script/Attach/Attach.ts: loads the probe addon in the target and returns `"installed"`
 *
 * @module Water/Script/Attach/Attach
 *
 * ## Contract
 *
 * - Evaluates to `(Probe) -> "installed"`: loads the native probe addon at `Probe` into the current process and returns `"installed"`.
 * - `MUST` try `process.dlopen({ exports: {} }, Probe)` first; when `process.dlopen` is not a function it falls back to `Module._load(Probe, null, false)` from `process.getBuiltinModule("module")`, then to `require(Probe)`.
 * - Compiled by Rest at build time (`Compile::Probe!`) into `Script::Attach::Text`; called via `Runtime.callFunctionOn` with the probe path as the argument.
 *
 * ## Limits
 *
 * - Does not verify that the addon loaded or exported anything; both branches return `"installed"`.
 * - The fallback path requires `require` to be in scope in the evaluation context.
 * - Uses `process.dlopen` directly rather than the CJS loader, so no file-extension resolution happens on that path.
 */

(function (Probe: string): string {
	if (typeof process.dlopen === "function") {
		process.dlopen({ exports: {} }, Probe);

		return "installed";
	}

	const Module: any = process.getBuiltinModule("module");

	if (Module && typeof Module._load === "function") {
		Module._load(Probe, null, false);
	} else {
		require(Probe);
	}

	return "installed";
});
