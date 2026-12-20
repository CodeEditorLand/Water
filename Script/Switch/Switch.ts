/**
 * # Water/Script/Switch/Switch.ts: toggles the probe switch in the target
 *
 * @module Water/Script/Switch/Switch
 *
 * ## Contract
 *
 * - Evaluates to `(Mode) -> string`: calls `globalThis.__WaterNative.arm(Mode === "on")` and returns `Mode`; returns `"no-probe"` when `__WaterNative.arm` is not a function.
 * - When `Mode === "on"` and `__WaterNative.record` is a function, records one `CDP/switch` row with the target `Flow`/`PID` from `globalThis.__WaterParams` (empty stack, zero sizes) after arming; a recording failure surfaces as a call exception instead of being swallowed.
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

		if (Mode === "on" && typeof Native.record === "function") {
			const Params: any = (globalThis as any).__WaterParams || {};

			const Flow: string = Params.Flow || "flow";

			const PID: number =
				typeof Params.PID === "number" ? Params.PID : 0;

			Native.record(
				"CDP/switch",

				0,

				0,

				0,

				false,

				Flow,

				[],

				PID,

				"",

				"",
			);
		}

		return Mode;
	}

	return "no-probe";
});
