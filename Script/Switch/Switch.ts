/**
 * # Water/Script/Switch/Switch.ts: toggles the probe switch in the target
 *
 * @module Water/Script/Switch/Switch
 *
 * ## Contract
 *
 * - Evaluates to `(Mode) -> string`: calls `globalThis.__WaterNative.arm(Mode === "on")` and returns `Mode`; returns `"no-probe"` when `__WaterNative.arm` is not a function.
 * - Compiled by Rest at build time (`Compile::Probe!`) into `Script::Switch::Text`; called via `Runtime.callFunctionOn` with `"on"` or `"off"` as the argument.
 *
 * ## Limits
 *
 * - Treats every `Mode` other than `"on"` as off; it does not validate the argument.
 * - Does not report whether the switch actually changed.
 */

(function (Mode: string): string {
	const Native: any = globalThis.__WaterNative;

	if (Native && typeof Native.arm === "function") {
		Native.arm(Mode === "on");

		return Mode;
	}

	return "no-probe";
});
