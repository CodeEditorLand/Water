/**
 * # Water/Extension/Extension.ts: procedural fuzz driver over the VS Code API
 *
 * @module Water/Extension
 *
 * ## Contract
 *
 * - `exports.activate(<Context>)`: registers `waterProbe.fuzz`, `waterProbe.find` and `waterProbe.ui`, then runs `FuzzAll(0, "")`, `UIDrive(...)` and any attached synthetic runner sequentially with failures swallowed.
 * - `exports.deactivate()`: no-op.
 * - `exports.__WaterTypedArgs(<Surface>) -> Promise<any[] | null>`: exposes typed argument synthesis.
 * - `exports.__WaterUIDrive(Native) -> Promise<string[]>` and `exports.__WaterLoadUIScenarios() -> any[]`: runtime test hooks for the UI driver and scenario loader.
 * - `MUST` drive every non-skipped dictionary surface once, in deterministic order, by its policy strategy (`Fuzz`, `Mock`, `Sandbox`, `Skip`), awaiting each step to settlement without wall-clock timeouts, deadlines, concurrency or random inputs.
 * - `MUST` guard `commands.executeCommand` to the `waterProbe.find` probe command.
 * - `MUST` record each call through `__WaterNative.record` with the exact surface as the port.
 * - `MUST` load generated UI scenarios from `UIScenarios.json` beside the compiled extension, dedupe and sort them by `Id`, drive at most `MaxUIScenarios` safe scenarios by `Kind` (`command`, `menu`, `view`) with `Step` equal to the scenario `Id`, and fall back to the fixed UI sequence when no scenario file or scenarios are present.
 *
 * ## Limits
 *
 * - Depends on generated `SurfaceTable.json`, `FuzzSkip.json`, `API.json`, `UIScenarios.json` and `Dictionary.json` beside the compiled extension; missing files fall back to empty tables or the fixed UI sequence.
 * - Does not mock native open/save dialogs; `IsSafelyMockable` rejects them.
 * - Does not guarantee that fuzzed calls are free of side effects outside the guarded command.
 */

const VSCode: any = require("vscode");

const Fs: any = require("fs");

const DictionaryPath: string = require("path").join(
	__dirname,

	"Dictionary.json",
);

/** Load observed surface ids from the generated `SurfaceTable.json`, or `null`. */
function LoadTableSurfaces(): string[] | null {
	try {
		const Raw: any = JSON.parse(
			Fs.readFileSync(
				require("path").join(__dirname, "SurfaceTable.json"),

				"utf8",
			),
		);

		if (!Array.isArray(Raw.surfaces)) return null;

		const Surfaces: string[] = [];

		for (const Entry of Raw.surfaces) {
			if (!Entry || Entry.observed !== true) continue;

			if (typeof Entry.id === "string" && Entry.id.length > 0)
				Surfaces.push(Entry.id);
		}

		return Surfaces;
	} catch (Error) {
		return null;
	}
}

/** Load surfaces from the surface table, falling back to `Dictionary.json`. */
function LoadSurfaces(): string[] {
	const From_Table: string[] | null = LoadTableSurfaces();

	if (From_Table !== null) return From_Table;

	try {
		const Raw: any = JSON.parse(Fs.readFileSync(DictionaryPath, "utf8"));

		return Array.isArray(Raw.surfaces) ? Raw.surfaces : [];
	} catch (Error) {
		return [];
	}
}

/** Case-insensitive fuzzy subsequence match: every character of `Query` appears in order in `Text`. */
function FuzzyScore(Query: string, Text: string): number {
	let Qi = 0;

	let Score = 0;

	let Last = -1;

	for (let Ti = 0; Ti < Text.length && Qi < Query.length; Ti += 1) {
		if (Text[Ti].toLowerCase() === Query[Qi].toLowerCase()) {
			Score += Last === -1 ? 1 : 1 + (Ti - Last === 1 ? 2 : 0);

			Last = Ti;

			Qi += 1;
		}
	}

	return Qi === Query.length ? Score : 0;
}

/** Return up to `Limit` surfaces scored by fuzzy match against `Query`. */
function FuzzyFind(Surfaces: string[], Query: string, Limit: number): string[] {
	return Surfaces.map((Surface, Index) => ({
		Index: Index,
		Score: FuzzyScore(Query, Surface),
		Surface: Surface,
	}))
		.filter((Item) => Item.Score > 0)
		.sort((A, B) => B.Score - A.Score || A.Index - B.Index)
		.slice(0, Limit)
		.map((Item) => Item.Surface);
}

// Deterministic fuzz execution: surfaces run one at a time in selection
// order and every call is awaited to settlement, so no wall-clock timeout,
// deadline, concurrency or random input can change the recorded event set.
let SandboxIndex: number = 0;

/**
 * Load strategy maps from `FuzzSkip.json` (generated from `Policy.json` by
 * Extension::Build), falling back to `globalThis.__WaterFuzzSkip`.
 */
function LoadFuzzSkipData(): any {
	try {
		const Raw: any = require("./FuzzSkip.json");

		if (
			Raw &&
			(Array.isArray(Raw.FuzzSkip) ||
				Array.isArray(Raw.Fuzzable) ||
				Array.isArray(Raw.Mock) ||
				Array.isArray(Raw.Sandbox))
		)
			return Raw;
	} catch (Error) {}

	const Global: any = (globalThis as any).__WaterFuzzSkip;

	if (Array.isArray(Global)) return { FuzzSkip: Global };

	if (Global && typeof Global === "object") return Global;

	return { FuzzSkip: [], Fuzzable: [], Mock: [], Sandbox: [] };
}

const FuzzSkipData: any = LoadFuzzSkipData();

const FuzzSkipEntries: any[] = Array.isArray(FuzzSkipData.FuzzSkip)
	? FuzzSkipData.FuzzSkip
	: [];

const FuzzSkip: string[] = FuzzSkipEntries.map((Entry: any) =>
	Entry && typeof Entry.Surface === "string" ? Entry.Surface : "",
).filter((Surface: string) => Surface.length > 0);

const FuzzSkipReasons: { [Key: string]: string } = {};

for (const Entry of FuzzSkipEntries) {
	if (Entry && typeof Entry.Surface === "string") {
		FuzzSkipReasons[Entry.Surface] =
			typeof Entry.Reason === "string" ? Entry.Reason : "";
	}
}

/** Whether `Surface` is listed in the skip strategy. */
function IsFuzzSkipped(Surface: string): boolean {
	return FuzzSkip.indexOf(Surface) >= 0;
}

/** Reason recorded for a skipped surface, or an empty string. */
function FuzzSkipReason(Surface: string): string {
	return FuzzSkipReasons[Surface] || "";
}

const MockEntries: any[] = Array.isArray(FuzzSkipData.Mock)
	? FuzzSkipData.Mock
	: [];

const SandboxEntries: any[] = Array.isArray(FuzzSkipData.Sandbox)
	? FuzzSkipData.Sandbox
	: [];

const FuzzableEntries: any[] = Array.isArray(FuzzSkipData.Fuzzable)
	? FuzzSkipData.Fuzzable
	: [];

// Per-surface strategy map: Fuzzable -> Fuzz, Mock -> Mock, Sandbox ->
// Sandbox, FuzzSkip -> Skip (Skip wins on overlap). Exact surface names stay
// the Port keys.
const StrategyBySurface: { [Key: string]: string } = {};

/** Assign `Strategy` to every surface named in `Entries`. */
function RegisterStrategy(Entries: any[], Strategy: string): void {
	for (const Entry of Entries) {
		const Surface =
			typeof Entry === "string"
				? Entry
				: Entry && typeof Entry.Surface === "string"
					? Entry.Surface
					: "";

		if (Surface.length > 0) StrategyBySurface[Surface] = Strategy;
	}
}

RegisterStrategy(FuzzableEntries, "Fuzz");

RegisterStrategy(MockEntries, "Mock");

RegisterStrategy(SandboxEntries, "Sandbox");

RegisterStrategy(FuzzSkipEntries, "Skip");

// Unknown surfaces default to Fuzz for backwards compatibility with policies
// that only list skip entries.
function StrategyFor(Surface: string): string {
	const Known = StrategyBySurface[Surface];

	if (Known) return Known;

	return IsFuzzSkipped(Surface) ? "Skip" : "Fuzz";
}

/**
 * Load typed parameter maps (`Namespace.Name` -> first-overload parameter
 * arrays) from `API.json` (generated from `Schema.json` by Extension::Build),
 * falling back to `globalThis.__WaterAPI`.
 */
const APIPath: string = require("path").join(__dirname, "API.json");

/** Read and validate the typed parameter map from `API.json`. */
function LoadAPIParams(): { [Key: string]: any[] } {
	try {
		const Raw: any = JSON.parse(Fs.readFileSync(APIPath, "utf8"));

		if (Raw && typeof Raw === "object" && !Array.isArray(Raw)) {
			const Out: { [Key: string]: any[] } = {};

			for (const Key of Object.keys(Raw)) {
				if (Array.isArray(Raw[Key])) Out[Key] = Raw[Key];
			}

			return Out;
		}
	} catch (Error) {}

	const Global: any = (globalThis as any).__WaterAPI;

	if (Global && typeof Global === "object") return Global;

	return {};
}

const APIParams: { [Key: string]: any[] } = LoadAPIParams();

/** Convert `VSCodeAPI/<ns>/<member>` to the `Namespace.Member` API map key, or `""`. */
function SurfaceMethodKey(Surface: string): string {
	const Parts: string[] = Surface.split("/");

	if (Parts.length < 3) return "";

	return (Parts[1] || "") + "." + (Parts[2] || "");
}

let ProbeDocumentPromise: Promise<any> | undefined;

/** Lazily open one untitled probe document for arguments that need a `TextDocument`. */
function ProbeDocument(): Promise<any> {
	if (!ProbeDocumentPromise) {
		try {
			const Uri: any = VSCode.Uri.parse("untitled:water-probe.ts");

			ProbeDocumentPromise = Promise.resolve(
				VSCode.workspace.openTextDocument(Uri),
			).catch(() => undefined);
		} catch (Error) {
			ProbeDocumentPromise = Promise.resolve(undefined);
		}
	}

	return ProbeDocumentPromise;
}

/** Strip `readonly` and `vscode.` prefixes from a type name. */
function TypedTypeName(Type: string): string {
	let Out: string = String(Type || "").trim();

	if (Out.indexOf("readonly ") === 0) Out = Out.slice(9).trim();

	if (Out.indexOf("vscode.") === 0) Out = Out.slice(7);

	return Out;
}

/**
 * Splits a type text on top-level `|` only (generic/object/array nesting is
 * kept intact), so `Thenable<T | undefined>` stays one branch.
 */
function TopLevelUnion(Type: string): string[] {
	const Parts: string[] = [];

	let Depth: number = 0;

	let Start: number = 0;

	for (let Index = 0; Index < Type.length; Index += 1) {
		const Character: string = Type[Index];

		if (
			Character === "<" ||
			Character === "(" ||
			Character === "{" ||
			Character === "["
		) {
			Depth += 1;
		} else if (
			Character === ">" ||
			Character === ")" ||
			Character === "}" ||
			Character === "]"
		) {
			Depth = Math.max(0, Depth - 1);
		} else if (Character === "|" && Depth === 0) {
			Parts.push(Type.slice(Start, Index).trim());

			Start = Index + 1;
		}
	}

	Parts.push(Type.slice(Start).trim());

	return Parts;
}

/** Synthesise a sample value for a schema type string, or `undefined`. */
async function TypedSample(Type: string, Optional: boolean): Promise<any> {
	const Text: string = String(Type || "").trim();

	if (!Text) return undefined;

	const Branches: string[] = TopLevelUnion(Text);

	if (Branches.length > 1) {
		const HasUndefined: boolean = Branches.some(
			(Each: string) => Each === "undefined" || Each === "null",
		);

		if (HasUndefined && Optional) return undefined;

		for (const Each of Branches) {
			if (Each === "undefined" || Each === "null") continue;

			return await TypedSample(Each, Optional);
		}

		return undefined;
	}

	if (Text.indexOf("Thenable<") === 0 || Text.indexOf("Promise<") === 0) {
		return undefined;
	}

	if (Text.slice(-2) === "[]") return [];

	const Name: string = TypedTypeName(Text);

	if (Name.indexOf("Array<") === 0 || Name.indexOf("ReadonlyArray<") === 0) {
		return [];
	}

	if (Name === "DocumentSelector") return "*";

	if (Name === "Uri") return VSCode.Uri.file("/tmp/water-probe");

	if (Name === "Position") return new VSCode.Position(0, 0);

	if (Name === "Range") return new VSCode.Range(0, 0, 0, 0);

	if (Name === "Location") {
		return new VSCode.Location(
			VSCode.Uri.file("/tmp/water-probe"),

			new VSCode.Position(0, 0),
		);
	}

	if (Name === "TextDocument") {
		if (Optional) return undefined;

		return await ProbeDocument();
	}

	if (Name === "CancellationToken") {
		if (typeof VSCode.CancellationTokenSource === "function") {
			return new VSCode.CancellationTokenSource().token;
		}

		return {
			isCancellationRequested: false,

			onCancellationRequested: () => ({ dispose: () => {} }),
		};
	}

	if (Name === "Disposable") return { dispose: () => {} };

	if (Name === "string") return "water";

	if (Name === "number") return 0;

	if (Name === "boolean") return false;

	if (
		Name.slice(-7) === "Options" ||
		Name.slice(-8) === "Metadata" ||
		Name.slice(-8) === "Provider" ||
		Name.indexOf("{") === 0 ||
		Name.indexOf("Record<") === 0
	) {
		return {};
	}

	return undefined;
}

/**
 * Build the typed argument list for `VSCodeAPI/<ns>/<method>` from the
 * generated API map. Returns null when the method is absent or a parameter is
 * malformed so the caller can fall back to fuzzy samples. Trailing optional
 * parameters are omitted.
 */
async function BuildTypedArgs(Surface: string): Promise<any[] | null> {
	const Key: string = SurfaceMethodKey(Surface);

	if (!Key) return null;

	const Params: any[] = APIParams[Key];

	if (!Array.isArray(Params)) return null;

	let Last: number = Params.length;

	while (Last > 0) {
		const Param: any = Params[Last - 1];

		if (Param && typeof Param === "object" && Param.optional === true) {
			Last -= 1;
		} else {
			break;
		}
	}

	const Args: any[] = [];

	for (let Index = 0; Index < Last; Index += 1) {
		const Param: any = Params[Index];

		if (
			!Param ||
			typeof Param !== "object" ||
			typeof Param.type !== "string" ||
			!Param.type.trim()
		) {
			return null;
		}

		const Optional: boolean = Param.optional === true;

		Args.push(await TypedSample(Param.type, Optional));
	}

	return Args;
}

/** Deduplicates exact surface names, preserving dictionary order. */
function UniqueSurfaces(Surfaces: string[]): string[] {
	const Seen: { [Key: string]: boolean } = {};

	const Out: string[] = [];

	for (const Surface of Surfaces) {
		if (!Surface || Seen[Surface]) continue;

		Seen[Surface] = true;

		Out.push(Surface);
	}

	return Out;
}

/**
 * Deterministic selection: dedupe, drop skip-strategy surfaces, then
 * fuzzy-find on `Query` or take the first `Limit` (`Limit <= 0` means every
 * non-skip surface; each is then executed by its own strategy).
 */
function SelectSurfaces(
	Surfaces: string[],

	Query: string,

	Limit: number,
): string[] {
	const Safe: string[] = UniqueSurfaces(Surfaces).filter(
		(Surface) => StrategyFor(Surface) !== "Skip",
	);

	if (Query) return FuzzyFind(Safe, Query, Limit > 0 ? Limit : Safe.length);

	return Limit > 0 ? Safe.slice(0, Limit) : Safe;
}

/** Fuzzy sample argument derived from a member name and its index. */
function SampleFor(Name: string, Index: number): any {
	const Lower = Name.toLowerCase();

	if (Lower.indexOf("uri") >= 0)
		return VSCode.Uri.parse("file:///water/fuzz-" + Index + ".ts");

	if (Lower.indexOf("range") >= 0 && VSCode.Range)
		return new VSCode.Range(0, 0, 0, 0);

	if (Lower.indexOf("position") >= 0 && VSCode.Position)
		return new VSCode.Position(0, 0);

	if (Lower.indexOf("location") >= 0 && VSCode.Location)
		return new VSCode.Location(
			VSCode.Uri.parse("file:///water/fuzz.ts"),

			new VSCode.Position(0, 0),
		);

	if (Lower.indexOf("token") >= 0)
		return {
			isCancellationRequested: false,

			onCancellationRequested: () => ({ dispose: () => {} }),
		};

	if (Lower.indexOf("options") >= 0) return {};

	if (
		Lower.indexOf("count") >= 0 ||
		Lower.indexOf("index") >= 0 ||
		Lower.indexOf("line") >= 0 ||
		Lower.indexOf("column") >= 0 ||
		Lower.indexOf("offset") >= 0 ||
		Lower.indexOf("length") >= 0
	)
		return Index;

	if (
		Lower.indexOf("enabled") >= 0 ||
		Lower.indexOf("force") >= 0 ||
		Lower.indexOf("flag") >= 0
	)
		return false;

	if (
		Lower.indexOf("id") >= 0 ||
		Lower.indexOf("name") >= 0 ||
		Lower.indexOf("command") >= 0
	)
		return "water.fuzz." + Index;

	if (
		Lower.indexOf("text") >= 0 ||
		Lower.indexOf("value") >= 0 ||
		Lower.indexOf("query") >= 0
	)
		return "water";

	if (Lower.indexOf("selector") >= 0) return "*";

	const Variants: any[] = [undefined, "water", 0, false, {}, []];

	return Variants[Index % Variants.length];
}

/** Short error message (160 chars) for a thrown value. */
function Describe(Error: any): string {
	if (!Error) return "";

	return Error && Error.message
		? String(Error.message).slice(0, 160)
		: String(Error).slice(0, 160);
}

/** Bounded JSON text sample (<= 512 chars) of an argument or result value. */
function BoundedSample(Value: any): string {
	try {
		let Raw: string = "";

		if (Value === undefined) Raw = "null";
		else if (typeof Value === "string") Raw = Value;
		else if (
			typeof Buffer !== "undefined" &&
			Buffer &&
			((typeof Buffer.isBuffer === "function" &&
				Buffer.isBuffer(Value)) ||
				Value instanceof Uint8Array)
		) {
			Raw = "<bytes:" + Value.byteLength + ">";
		} else {
			const Text: any = JSON.stringify(Value);

			Raw = Text === undefined ? "null" : Text;
		}

		return Raw.length > 512 ? Raw.slice(0, 512) : Raw;
	} catch (Error) {
		return "";
	}
}

/**
 * Forwards a row to the native recorder with optional bounded samples,
 * falling back to the legacy argument shape when the native rejects them.
 */
function RecordNative(
	Native: any,

	Port: string,

	ArgsBytes: number,

	ResultBytes: number,

	DurationMS: number,

	Error: boolean,

	Flow: string,

	Stack: string[],

	PID: number,

	ArgsText: string,

	ResultText: string,
): void {
	if (!Native || typeof Native.record !== "function") return;

	try {
		Native.record(
			Port,

			ArgsBytes,

			ResultBytes,

			DurationMS,

			Error,

			Flow,

			Stack,

			PID,

			ArgsText,

			ResultText,
		);

		return;
	} catch (First) {}

	try {
		Native.record(
			Port,

			ArgsBytes,

			ResultBytes,

			DurationMS,

			Error,

			Flow,

			Stack,

			PID,
		);
	} catch (Second) {}
}

/** Invoke one surface with typed or fuzzy arguments and record the outcome. */
async function FuzzSurface(Surface: string, Native: any): Promise<any> {
	const Parts: string[] = Surface.split("/");

	const Member: string = Parts[2] || "";

	const Target: any = VSCode[Parts[1] || ""];

	const Fn: any = Target ? Target[Member] : undefined;

	const Result: any = {
		DurationMS: 0,

		Error: "",

		Ok: false,

		Surface: Surface,
	};

	let Args: any[] = [];

	let Returned: any = undefined;

	if (typeof Fn !== "function") {
		Result.Error = "not-callable";
	} else {
		if (Surface === "VSCodeAPI/commands/executeCommand") {
			// Guard: only invoke our own no-side-effect probe command instead
			// of an arbitrary fuzzed command identifier.
			Args.push("waterProbe.find");
		} else {
			let Typed: any[] | null = null;

			try {
				Typed = await BuildTypedArgs(Surface);
			} catch (Error) {
				Typed = null;
			}

			if (Typed !== null) {
				Args = Typed;
			} else {
				const Arity: number = Math.min(Math.max(Fn.length || 0, 1), 3);

				for (let Index = 0; Index < Arity; Index += 1)
					Args.push(SampleFor(Member, Index));
			}
		}

		const Start: number = Date.now();

		try {
			const Value: any = Fn.apply(Target, Args);

			if (Value && typeof Value.then === "function") {
				await Value.then(
					(Resolved: any) => {
						Returned = Resolved;
					},

					() => undefined,
				);
			} else {
				Returned = Value;
			}

			Result.Ok = true;
		} catch (Error) {
			Result.Error = Describe(Error);
		}

		Result.DurationMS = Date.now() - Start;
	}

	RecordNative(
		Native,

		Surface,

		Surface.length,

		Result.Error.length,

		Result.DurationMS,

		!Result.Ok,

		"fuzz/" + (Result.Ok ? "ok" : "fail"),

		Result.Error ? [Surface, Result.Error] : [Surface],

		process.pid,

		BoundedSample(Args),

		BoundedSample(Result.Error ? Result.Error : Returned),
	);

	return Result;
}

/**
 * Native open/save dialogs cannot be cancelled from the extension host, so
 * Mock skips them instead of leaving a modal open.
 */
function IsSafelyMockable(Member: string): boolean {
	const Lower = Member.toLowerCase();

	if (Lower.indexOf("opendialog") >= 0 || Lower.indexOf("savedialog") >= 0)
		return false;

	return true;
}

/**
 * Minimal argument list for a safe mock call: at most one sample argument,
 * with picker/dialog shapes and the guarded executeCommand probe.
 */
function MinimalArgs(Member: string, Fn: any, Surface: string): any[] {
	if (Surface === "VSCodeAPI/commands/executeCommand")
		return ["waterProbe.find"];

	const Lower = Member.toLowerCase();

	const Arity: number = Math.min(Math.max(Fn.length || 0, 0), 1);

	if (Arity === 0) return [];

	if (Lower.indexOf("quickpick") >= 0 || Lower.indexOf("pick") >= 0)
		return [[]];

	if (Lower.indexOf("inputbox") >= 0 || Lower.indexOf("dialog") >= 0)
		return [{}];

	return [SampleFor(Member, 0)];
}

/** Invoke one surface with minimal arguments and cancel leftover quick inputs. */
async function MockSurface(Surface: string, Native: any): Promise<any> {
	const Parts: string[] = Surface.split("/");

	const Member: string = Parts[2] || "";

	const Target: any = VSCode[Parts[1] || ""];

	const Fn: any = Target ? Target[Member] : undefined;

	const Result: any = {
		DurationMS: 0,

		Error: "",

		Ok: false,

		Strategy: "mock",

		Surface: Surface,
	};

	let Args: any[] = [];

	let Returned: any = undefined;

	if (!IsSafelyMockable(Member)) return null;

	if (typeof Fn !== "function") {
		Result.Error = "not-callable";
	} else {
		Args = MinimalArgs(Member, Fn, Surface);

		const Start: number = Date.now();

		try {
			const Value: any = Fn.apply(Target, Args);

			if (Value && typeof Value.then === "function") {
				await Value.then(
					(Resolved: any) => {
						Returned = Resolved;
					},

					() => undefined,
				);
			} else {
				Returned = Value;
			}

			Result.Ok = true;
		} catch (Error) {
			Result.Error = Describe(Error);
		}

		Result.DurationMS = Date.now() - Start;
	}

	RecordNative(
		Native,

		Surface,

		Surface.length,

		Result.Error.length,

		Result.DurationMS,

		!Result.Ok,

		"mock/" + (Result.Ok ? "ok" : "fail"),

		Result.Error ? [Surface, Result.Error] : [Surface],

		process.pid,

		BoundedSample(Args),

		BoundedSample(Result.Error ? Result.Error : Returned),
	);

	return Result;
}

/** Whether the document (or URI) uses the `untitled` scheme. */
function IsUntitled(Doc: any, Uri: any): boolean {
	const Value: any = Doc && Doc.uri ? Doc.uri : Uri;

	return !!Value && Value.scheme === "untitled";
}

/** Build a `WorkspaceEdit` inserting a comment at the start of the scratch URI. */
function SandboxEdit(ScratchUri: any): any {
	if (typeof VSCode.WorkspaceEdit === "function") {
		const Edit: any = new VSCode.WorkspaceEdit();

		if (typeof Edit.insert === "function" && VSCode.Position) {
			try {
				Edit.insert(
					ScratchUri,

					new VSCode.Position(0, 0),

					"// water sandbox\n",
				);
			} catch (Error) {}
		}

		return Edit;
	}

	return { changes: {} };
}

/** Choose a sandbox-safe argument for one parameter of `Member`. */
function SandboxArg(
	Member: string,

	Index: number,

	ScratchUri: any,

	Doc: any,
): any {
	const Lower = Member.toLowerCase();

	if (Lower.indexOf("edit") >= 0) return SandboxEdit(ScratchUri);

	if (Lower.indexOf("document") >= 0) return Doc || ScratchUri;

	if (Lower.indexOf("uri") >= 0) return ScratchUri;

	return SampleFor(Member, Index);
}

/** Invoke one surface against an untitled scratch document only. */
async function SandboxSurface(Surface: string, Native: any): Promise<any> {
	const Parts: string[] = Surface.split("/");

	const Member: string = Parts[2] || "";

	const Target: any = VSCode[Parts[1] || ""];

	const Fn: any = Target ? Target[Member] : undefined;

	const Result: any = {
		DurationMS: 0,

		Error: "",

		Ok: false,

		Strategy: "sandbox",

		Surface: Surface,
	};

	let Args: any[] = [];

	let Returned: any = undefined;

	const ScratchUri: any = VSCode.Uri.parse(
		"untitled:water-sandbox-" + SandboxIndex + ".ts",
	);

	SandboxIndex += 1;

	try {
		const Doc: any = await VSCode.workspace.openTextDocument(ScratchUri);

		if (!IsUntitled(Doc, ScratchUri)) {
			Result.Error = "not-untitled";
		} else if (typeof Fn !== "function") {
			Result.Error = "not-callable";
		} else {
			const Arity: number = Math.min(Math.max(Fn.length || 0, 1), 3);

			for (let Index = 0; Index < Arity; Index += 1)
				Args.push(SandboxArg(Member, Index, ScratchUri, Doc));

			const Start: number = Date.now();

			try {
				const Value: any = Fn.apply(Target, Args);

				if (Value && typeof Value.then === "function") {
					await Value.then(
						(Resolved: any) => {
							Returned = Resolved;
						},

						() => undefined,
					);
				} else {
					Returned = Value;
				}

				Result.Ok = true;
			} catch (Error) {
				Result.Error = Describe(Error);
			}

			Result.DurationMS = Date.now() - Start;
		}
	} catch (Error) {
		Result.Error = Describe(Error);
	}

	RecordNative(
		Native,

		Surface,

		Surface.length,

		Result.Error.length,

		Result.DurationMS,

		!Result.Ok,

		"sandbox/" + (Result.Ok ? "ok" : "fail"),

		Result.Error ? [Surface, Result.Error] : [Surface],

		process.pid,

		BoundedSample(Args),

		BoundedSample(Result.Error ? Result.Error : Returned),
	);

	return Result;
}

/** Dispatch one surface by its policy strategy. */
async function RunSurface(Surface: string, Native: any): Promise<any> {
	const Strategy: string = StrategyFor(Surface);

	if (Strategy === "Skip") return null;

	if (Strategy === "Mock") return MockSurface(Surface, Native);

	if (Strategy === "Sandbox") return SandboxSurface(Surface, Native);

	return FuzzSurface(Surface, Native);
}

/** Run selected surfaces sequentially in selection order and return the summary. */
async function FuzzAll(Limit: number, Query: string): Promise<any> {
	const Surfaces: string[] = LoadSurfaces();

	const Selected: string[] = SelectSurfaces(Surfaces, Query, Limit);

	const Skipped: number = UniqueSurfaces(Surfaces).filter(
		(Surface) => StrategyFor(Surface) === "Skip",
	).length;

	const Native: any = globalThis.__WaterNative;

	const Start: number = Date.now();

	const Results: any[] = [];

	for (const Surface of Selected) {
		const Outcome: any = await RunSurface(Surface, Native);

		if (Outcome) Results.push(Outcome);
	}

	const Summary: any = {
		deferred: 0,

		elapsed: Date.now() - Start,

		failed: Results.filter((Item) => !Item.Ok).length,

		ok: Results.filter((Item) => Item.Ok).length,

		results: Results,

		selected: Selected.length,

		skipped: Skipped,

		total: Surfaces.length,
	};

	console.log(
		"[WaterFuzz]",

		JSON.stringify({
			deferred: Summary.deferred,
			elapsed: Summary.elapsed,
			failed: Summary.failed,
			ok: Summary.ok,
			selected: Summary.selected,
			skipped: Summary.skipped,
			total: Summary.total,
		}),
	);

	return Summary;
}

/** Maximum number of generated UI scenarios driven in one pass. */
const MaxUIScenarios: number = 32;

/** Lower-case command fragments that are unsafe to drive from scenarios. */
const UnsafeUICommand: string[] = [
	"close",

	"delete",

	"exit",

	"install",

	"kill",

	"openexternal",

	"quit",

	"reload",

	"remove",

	"restart",

	"shutdown",

	"terminate",

	"uninstall",

	"update",
];

/** Whether `Command` is a bounded, safe generated UI command. */
function IsSafeUICommand(Command: string): boolean {
	if (!Command || Command.length > 128) return false;

	if (/[\s]/.test(Command)) return false;

	const Lower: string = Command.toLowerCase();

	for (const Word of UnsafeUICommand) {
		if (Lower.indexOf(Word) >= 0) return false;
	}

	return true;
}

/** Resolve the command a scenario drives by its contribution kind. */
function UICommandOf(Scenario: any): string {
	const Kind: string = typeof Scenario.Kind === "string" ? Scenario.Kind : "";

	const Command: string =
		typeof Scenario.Command === "string" ? Scenario.Command : "";

	if (Kind === "command" || Kind === "menu") return Command;

	if (Kind === "view") {
		const Container: string =
			typeof Scenario.Container === "string" ? Scenario.Container : "";

		return (
			Command ||
			(Container ? "workbench.view.extension." + Container : "")
		);
	}

	return "";
}

/** Whether a scenario has a supported kind and a safe command to drive. */
function IsDrivableUIScenario(Scenario: any): boolean {
	const Kind: string = typeof Scenario.Kind === "string" ? Scenario.Kind : "";

	if (Kind !== "command" && Kind !== "menu" && Kind !== "view") return false;

	return IsSafeUICommand(UICommandOf(Scenario));
}

/** Load generated scenarios from `UIScenarios.json`, deduped and sorted by `Id`. */
function LoadUIScenarios(): any[] {
	try {
		const Raw: any = JSON.parse(
			Fs.readFileSync(
				require("path").join(__dirname, "UIScenarios.json"),

				"utf8",
			),
		);

		const Items: any[] = Array.isArray(Raw)
			? Raw
			: Raw && Array.isArray(Raw.scenarios)
				? Raw.scenarios
				: [];

		const ByID: { [Key: string]: any } = {};

		for (const Item of Items) {
			if (!Item || typeof Item !== "object") continue;

			const ID: string = typeof Item.Id === "string" ? Item.Id : "";

			if (!ID || ByID[ID]) continue;

			ByID[ID] = Item;
		}

		const IDs: string[] = Object.keys(ByID).sort();

		const Out: any[] = [];

		for (const ID of IDs) Out.push(ByID[ID]);

		return Out;
	} catch (Error) {
		return [];
	}
}

/** Execute one generated scenario by its contribution kind. */
async function DriveUIScenario(Scenario: any): Promise<void> {
	const Kind: string = typeof Scenario.Kind === "string" ? Scenario.Kind : "";

	const Command: string = UICommandOf(Scenario);

	if (Kind === "command" || Kind === "menu" || Kind === "view") {
		await VSCode.commands.executeCommand(Command);
	}
}

/** Drive the workbench UI through generated scenarios or a fixed fallback sequence. */
async function UIDrive(Native: any): Promise<any> {
	const Steps: string[] = [];

	const Store = (): any => {
		const Current: any = Native || (globalThis as any).__WaterNative;

		return Current && typeof Current.record === "function"
			? Current
			: undefined;
	};

	const Record = (
		Step: string,

		Surfaces: string[],

		Ok: boolean,

		Ms: number,

		ErrorText: string,
	): void => {
		Steps.push(Step + ":" + (Ok ? "ok" : "fail"));

		const Current: any = Store();

		if (Current) {
			const Detail: string[] = ErrorText ? [Step, ErrorText] : [Step];

			for (const Surface of Surfaces) {
				RecordNative(
					Current,

					Surface,

					Step.length,

					ErrorText.length,

					Ms,

					!Ok,

					"ui/" + (Ok ? "ok" : "fail"),

					Detail,

					process.pid,

					BoundedSample(Step),

					BoundedSample(Ok ? "ok" : ErrorText || "fail"),
				);
			}
		}
	};

	const Run = async (
		Step: string,

		Surfaces: string[],

		Fn: () => Promise<any>,
	): Promise<void> => {
		const Start: number = Date.now();

		let Ok: boolean = true;

		let ErrorText: string = "";

		try {
			await Fn();
		} catch (Error) {
			Ok = false;

			ErrorText = Describe(Error);
		}

		Record(Step, Surfaces, Ok, Date.now() - Start, ErrorText);
	};

	const Scenarios: any[] = LoadUIScenarios();

	if (Scenarios.length > 0) {
		let Driven: number = 0;

		for (const Scenario of Scenarios) {
			if (Driven >= MaxUIScenarios) break;

			if (!IsDrivableUIScenario(Scenario)) continue;

			const ID: string = Scenario.Id;

			Driven += 1;

			await Run(ID, ["VSCodeAPI/commands/executeCommand"], async () => {
				await DriveUIScenario(Scenario);
			});
		}

		console.log(
			"[WaterUI]",

			JSON.stringify({
				failed: Steps.filter((Item) => Item.endsWith(":fail")).length,
				steps: Steps.length,
			}),
		);

		return Steps;
	}

	const Scratch: any = VSCode.Uri.parse("untitled:water-ui-drive.ts");

	const Second: any = VSCode.Uri.parse("untitled:water-ui-drive-2.ts");

	await Run(
		"open",

		[
			"VSCodeAPI/workspace/openTextDocument",

			"VSCodeAPI/window/showTextDocument",
		],

		async () => {
			const Doc: any = await VSCode.workspace.openTextDocument(Scratch);

			await VSCode.window.showTextDocument(Doc);
		},
	);

	await Run(
		"open_second",

		[
			"VSCodeAPI/workspace/openTextDocument",

			"VSCodeAPI/window/showTextDocument",
		],

		async () => {
			const Doc: any = await VSCode.workspace.openTextDocument(Second);

			await VSCode.window.showTextDocument(Doc);
		},
	);

	await Run("type", ["VSCodeAPI/window/activeTextEditor"], async () => {
		const Editor: any = VSCode.window.activeTextEditor;

		if (Editor)
			await Editor.edit((Builder: any) =>
				Builder.insert(
					new VSCode.Position(0, 0),

					"// water ui drive\n",
				),
			);
	});

	await Run("save", ["VSCodeAPI/commands/executeCommand"], async () => {
		await VSCode.commands.executeCommand("workbench.action.files.save");
	});

	await Run("quickopen", ["VSCodeAPI/commands/executeCommand"], async () => {
		await VSCode.commands.executeCommand(
			"workbench.action.quickOpen",

			"water",
		);
	});

	await Run("quickclose", ["VSCodeAPI/commands/executeCommand"], async () => {
		await VSCode.commands.executeCommand("workbench.action.closeQuickOpen");
	});

	await Run("commands", ["VSCodeAPI/commands/executeCommand"], async () => {
		await VSCode.commands.executeCommand("workbench.action.showCommands");
	});

	await Run(
		"commandclose",

		["VSCodeAPI/commands/executeCommand"],

		async () => {
			await VSCode.commands.executeCommand(
				"workbench.action.closeQuickOpen",
			);
		},
	);

	await Run("panel_show", ["VSCodeAPI/commands/executeCommand"], async () => {
		await VSCode.commands.executeCommand("workbench.action.togglePanel");
	});

	await Run("panel_hide", ["VSCodeAPI/commands/executeCommand"], async () => {
		await VSCode.commands.executeCommand("workbench.action.togglePanel");
	});

	await Run(
		"sidebar_hide",

		["VSCodeAPI/commands/executeCommand"],

		async () => {
			await VSCode.commands.executeCommand(
				"workbench.action.toggleSidebarVisibility",
			);
		},
	);

	await Run(
		"sidebar_show",

		["VSCodeAPI/commands/executeCommand"],

		async () => {
			await VSCode.commands.executeCommand(
				"workbench.action.toggleSidebarVisibility",
			);
		},
	);

	await Run(
		"terminal_show",

		["VSCodeAPI/commands/executeCommand"],

		async () => {
			await VSCode.commands.executeCommand(
				"workbench.action.terminal.new",
			);
		},
	);

	await Run(
		"terminal_hide",

		["VSCodeAPI/commands/executeCommand"],

		async () => {
			await VSCode.commands.executeCommand(
				"workbench.action.terminal.toggleTerminal",
			);
		},
	);

	await Run("split", ["VSCodeAPI/commands/executeCommand"], async () => {
		await VSCode.commands.executeCommand("workbench.action.splitEditor");
	});

	await Run("symbols", ["VSCodeAPI/commands/executeCommand"], async () => {
		await VSCode.commands.executeCommand(
			"vscode.executeDocumentSymbolProvider",

			Scratch,
		);
	});

	await Run("definition", ["VSCodeAPI/commands/executeCommand"], async () => {
		await VSCode.commands.executeCommand(
			"vscode.executeDefinitionProvider",

			Scratch,

			new VSCode.Position(0, 0),
		);
	});

	await Run("references", ["VSCodeAPI/commands/executeCommand"], async () => {
		await VSCode.commands.executeCommand(
			"vscode.executeReferenceProvider",

			Scratch,

			new VSCode.Position(0, 0),
		);
	});

	await Run("hover", ["VSCodeAPI/commands/executeCommand"], async () => {
		await VSCode.commands.executeCommand(
			"vscode.executeHoverProvider",

			Scratch,

			new VSCode.Position(0, 0),
		);
	});

	await Run("completion", ["VSCodeAPI/commands/executeCommand"], async () => {
		await VSCode.commands.executeCommand(
			"vscode.executeCompletionItemProvider",

			Scratch,

			new VSCode.Position(0, 0),
		);
	});

	await Run("close", ["VSCodeAPI/commands/executeCommand"], async () => {
		await VSCode.commands.executeCommand(
			"workbench.action.closeActiveEditor",
		);
	});

	await Run("close_all", ["VSCodeAPI/commands/executeCommand"], async () => {
		await VSCode.commands.executeCommand(
			"workbench.action.closeAllEditors",
		);
	});

	console.log(
		"[WaterUI]",

		JSON.stringify({
			failed: Steps.filter((Item) => Item.endsWith(":fail")).length,
			steps: Steps.length,
		}),
	);

	return Steps;
}

/** Typed argument builder exposed for tests and the synthetic layer. */
exports.__WaterTypedArgs = BuildTypedArgs;

/** UI driver and scenario loader exposed for tests. */
exports.__WaterUIDrive = UIDrive;

exports.__WaterLoadUIScenarios = LoadUIScenarios;

/** Register the probe commands and schedule the initial fuzz and UI drive. */
exports.activate = function (Context: any): void {
	if (Context && Context.subscriptions) {
		Context.subscriptions.push(
			VSCode.commands.registerCommand(
				"waterProbe.fuzz",

				(Query?: string, Limit?: number) =>
					FuzzAll(Limit || 64, Query || ""),
			),

			VSCode.commands.registerCommand(
				"waterProbe.find",

				(Query?: string, Limit?: number) =>
					FuzzyFind(LoadSurfaces(), Query || "", Limit || 32),
			),

			VSCode.commands.registerCommand("waterProbe.ui", () =>
				UIDrive((globalThis as any).__WaterNative),
			),
		);
	}

	// Limit 0 selects every non-skip dictionary surface (deduplicated),
	// then dispatches each by policy strategy in deterministic selection
	// order; fuzz, UI drive and synthetic runs settle one after another.
	(async () => {
		try {
			await FuzzAll(0, "");
		} catch (Error) {}

		try {
			await UIDrive((globalThis as any).__WaterNative);
		} catch (Error) {}

		try {
			const SyntheticRun: any = (globalThis as any).__WaterSyntheticRun;

			if (typeof SyntheticRun === "function") await SyntheticRun();
		} catch (Error) {}
	})();
};

/** Extension deactivation hook; nothing to release. */
exports.deactivate = function (): void {};
