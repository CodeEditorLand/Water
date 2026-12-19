/**
 * # Water/Script/Drain/Drain.ts: returns the in-memory probe events as a JSON array string
 *
 * @module Water/Script/Drain/Drain
 *
 * ## Contract
 *
 * - Evaluates to a string: `globalThis.__WaterNative.drain()` when `__WaterNative.drain` is a function, otherwise `"[]"`.
 * - Compiled by Rest at build time (`Compile::Probe!`) into `Script::Drain::Text`.
 *
 * ## Limits
 *
 * - Does not clear or own the event store; `__WaterNative.drain` decides what draining does.
 * - A missing `__WaterNative` is indistinguishable from an empty store: both yield `"[]"`.
 */

(function (): string {
	const Native: any = globalThis.__WaterNative;

	if (Native && typeof Native.drain === "function") {
		return Native.drain();
	}

	return "[]";
})();
