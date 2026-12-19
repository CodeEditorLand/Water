// Synthetic call runner and recorder: invokes each schema-derived call site
// with a bounded timeout and records through the native probe when present.
// Compiled by Rest at build time (Compile::Probe!) into
// Extension::Synthetic::Run::Text and appended to extension.js.

async function __WaterSyntheticCall(
	Surface: string,

	Invoke: () => any,
): Promise<any> {
	const Result = { DurationMS: 0, Error: "", Ok: false, Surface: Surface };

	const Start = Date.now();

	try {
		const Value = Invoke();

		if (Value && typeof Value.then === "function") {
			await Promise.race([
				Value.then(
					() => undefined,

					() => undefined,
				),

				new Promise((Resolve) => setTimeout(Resolve, 250)),
			]);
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
