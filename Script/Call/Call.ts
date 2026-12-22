/**
 * # Water/Script/Call/Call.ts: invokes the evaluated Attach function with the probe path
 *
 * @module Water/Script/Call/Call
 *
 * ## Contract
 *
 * - `Call(this, Probe) -> string`: calls `this(Probe)` and returns its result; `this` is the evaluated Attach function.
 * - Compiled by Rest at build time into `Script::Call::Text`.
 *
 * ## Limits
 *
 * - Does not load the addon itself; the bound `this` must be callable or the call throws.
 */

function Call(this: any, Probe: string): string {

	return this(Probe);
}
