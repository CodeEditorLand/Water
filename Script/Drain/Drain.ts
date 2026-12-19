// Drain: returns the in-memory probe events as a JSON array string.
// Compiled by Rest at build time (Compile::Probe!) into Script::Drain::Text.

declare const globalThis: any;

(function (): string {
	const Native: any = globalThis.__WaterNative;

	if (Native && typeof Native.drain === "function") {
		return Native.drain();
	}

	return "[]";
})();
