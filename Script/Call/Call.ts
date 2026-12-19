// Call: the functionDeclaration Runtime.callFunctionOn uses to invoke the
// evaluated Attach function with its arguments (this(Probe)).
// Compiled by Rest at build time into Script::Call::Text.

function Call(this: any, Probe: string): string {
	return this(Probe);
}
