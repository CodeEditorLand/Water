// Attach: loads the probe addon in the target and installs the probe.
// Compiled by Rest at build time (Compile::Probe!) into Script::Attach::Text.
// Called via Runtime.callFunctionOn with the probe path as an argument.
// Uses process.dlopen directly (no CJS loader) so it works from the inspector
// evaluation context and does not depend on the file extension.

declare const process: any;
declare const require: any;

(function (Probe: string): string {
	if (typeof process.dlopen === 'function') {
		process.dlopen({ exports: {} }, Probe);
		return 'installed';
	}

	const Module: any = process.getBuiltinModule('module');

	if (Module && typeof Module._load === 'function') {
		Module._load(Probe, null, false);
	} else {
		require(Probe);
	}

	return 'installed';
})
