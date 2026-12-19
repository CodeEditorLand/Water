// Switch: toggles the probe switch (silent <-> armed) in the target.
// Compiled by Rest at build time (Compile::Probe!) into Script::Switch::Text.
// Called via Runtime.callFunctionOn with the mode argument ("on" | "off").

declare const globalThis: any;

(function (Mode: string): string {
	const Native: any = globalThis.__WaterNative;

	if (Native && typeof Native.arm === "function") {
		Native.arm(Mode === "on");
		return Mode;
	}

	return "no-probe";
})
