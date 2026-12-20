// Test harness: requires the generated extension.js and prints the typed
// argument list synthesized for each requested VSCodeAPI surface.
// Usage: node typed-args.cjs <extension.js> <surface>...

const ExtensionPath = process.argv[2];
const Surfaces = process.argv.slice(3);
const Extension = require(ExtensionPath);

function Normalize(Value) {
	if (Value === undefined) return "__undefined__";

	if (typeof Value === "function") return "__function__";

	if (Array.isArray(Value)) return Value.map(Normalize);

	if (Value && typeof Value === "object") {
		const Out = {};

		for (const Key of Object.keys(Value).sort()) {
			Out[Key] = Normalize(Value[Key]);
		}

		return Out;
	}

	return Value;
}

(async () => {
	const Out = {};

	for (const Surface of Surfaces) {
		try {
			Out[Surface] = Normalize(await Extension.__WaterTypedArgs(Surface));
		} catch (Error) {
			Out[Surface] = { error: String(Error) };
		}
	}

	console.log(JSON.stringify(Out));
})().catch((Error) => {
	console.error(String(Error));
	process.exit(1);
});
