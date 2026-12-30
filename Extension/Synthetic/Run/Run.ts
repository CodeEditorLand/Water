/**
 * # Water/Extension/Synthetic/Run/Run.ts: synthetic call runner and recorder
 *
 * @module Water/Extension/Synthetic/Run
 *
 * ## Contract
 *
 * - `__WaterSyntheticCall(<Surface>, <Invoke>) -> Promise<any>`: invokes the call site, awaits returned thenables to settlement without wall-clock timeouts, and returns `{ Surface, Ok, Error, DurationMS }`.
 * - `__WaterSyntheticRecord(<Surface>, <Ok>, <ErrorText>, <DurationMS>)`: records the result through `globalThis.__WaterNative.record` when present.
 * - `__WaterSyntheticRun() -> Promise<any>`: runs every method in `__WaterSyntheticMethods` then every extra call site in `__WaterSyntheticExtras` sequentially and returns the summary counts; exposed as `globalThis.__WaterSyntheticRun` for the activation chain.
 * - `MUST NOT` throw from a call or record failure; errors are captured in `Result.Error` or swallowed.
 *
 * ## Limits
 *
 * - Compiled by Rest at build time into `Extension::Synthetic::Run::Text` and appended to extension.js; not a runnable module on its own.
 * - Does not retry failed calls or run calls in parallel.
 */

/** Invoke one synthetic call site, await settlement and record the result. */
async function __WaterSyntheticCall(
	Surface: string,

	Invoke: () => any,
): Promise<any> {

	const Result = { DurationMS: 0, Error: "", Ok: false, Surface: Surface };

	const Start = Date.now();

	try {
		const Value = Invoke();

		if (Value && typeof Value.then === "function") {
			await Value.then(
				() => undefined,

				() => undefined,
			);
		}

		Result.Ok = true;
	} catch (Error) {
		Result.Error = __WaterSyntheticDescribe(Error);
	}

	Result.DurationMS = Date.now() - Start;

	__WaterSyntheticRecord(
		Result.Surface,

		Result.Ok,

		Result.Error,

		Result.DurationMS,
	);

	return Result;
}

/** Forward one synthetic result to the native recorder when it is installed. */
function __WaterSyntheticRecord(
	Surface: string,

	Ok: boolean,

	ErrorText: string,

	DurationMS: number,
): void {

	const Native = globalThis.__WaterNative;

	if (Native && typeof Native.record === "function") {
		try {
			globalThis.__WaterNative.record(
				Surface,

				Surface.length,

				ErrorText.length,

				DurationMS,

				!Ok,

				"synthetic/" + (Ok ? "ok" : "fail"),

				ErrorText ? [Surface, ErrorText] : [Surface],

				process.pid,
			);
		} catch (Error) {}
	}
}

/** Run every synthetic method once and return the ok/failed summary. */
async function __WaterSyntheticRun(): Promise<any> {

	const Results = [];

	for (const Method of __WaterSyntheticMethods) {
		const Caller = __WaterSyntheticCalls[Method];

		Results.push(
			await __WaterSyntheticCall(
				"VSCodeAPI/languages/" + Method,

				Caller,
			),
		);
	}

	for (const Surface of Object.keys(__WaterSyntheticExtras)) {
		const Caller = __WaterSyntheticExtras[Surface];

		Results.push(await __WaterSyntheticCall(Surface, Caller));
	}

	const Summary = {
		failed: Results.filter((Item) => !Item.Ok).length,

		ok: Results.filter((Item) => Item.Ok).length,

		results: Results,

		total: Results.length,
	};

	console.log(
		"[WaterSynthetic]",

		JSON.stringify({
			failed: Summary.failed,

			ok: Summary.ok,

			total: Summary.total,
		}),
	);

	return Summary;
}

globalThis.__WaterSyntheticRun = __WaterSyntheticRun;
