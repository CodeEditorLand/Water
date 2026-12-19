//! # Extension::Synthetic: schema-driven synthetic extension generator
//!
//! ## What this is
//!
//! Generates a synthetic VS Code extension from `WaterSchema::Schema::Model`
//! facts:
//!
//! - `package.json`: `contributes.commands` gets one `waterProbe.call.<method>`
//!   command per exact `languages.register*Provider` schema method (plus the
//!   existing `waterProbe.fuzz` / `waterProbe.find` / `waterProbe.ui`), and
//!   `contributes.languages` declares the probe language; activation stays `*`.
//! - `extension.js`: the Rest-compiled `Extension.ts` driver plus generated
//!   call sites for every schema-derived `languages.register*Provider` surface,
//!   using type-derived sample arguments (`DocumentSelector` -> `"*"`, provider
//!   objects with minimal methods resolving values, `Uri`/`Position`/`Range`/
//!   `Location` samples), each recorded through `__WaterNative.record` with the
//!   exact `VSCodeAPI/languages/<method>` surface as `Port` and ok/fail in the
//!   flow field (`synthetic/ok` / `synthetic/fail`) and error flag.
//! - `FuzzSkip.json`: the per-strategy surface maps generated from
//!   `<WaterDir>/policy.json` (or an explicit policy path): `FuzzSkip`
//!   (Skip/External entries), `Fuzzable` (Fuzz surface names), `Mock`
//!   (Interactive entries) and `Sandbox` (Mutating entries), loaded by
//!   `Extension.ts` at activation.
//!
//! ## What it refuses
//!
//! - A schema with no `languages.register*Provider` method:
//!   `Schema_Has_No_Languages_Methods`.
//! - A method signature that cannot be parsed into parameters: returned as
//!   `Err` naming the method.
//! - A missing dictionary: `Dictionary_Missing`.
//! - A missing policy: `Policy_Missing`.
//! - A malformed policy: `Policy_Invalid: <reason>`.

use std::path::Path;

use WaterSchema::Schema::{Method, Model};

/// Writes the synthetic extension package into `Out`.
///
/// Writes `extension.js` (Rest-compiled base + schema-derived calls),
/// `package.json` (schema-derived contributes), `dictionary.json`, and the
/// generated `FuzzSkip.json`. Returns the number of generated schema method
/// call sites.
pub fn Fn(Model:&Model, Dictionary:&Path, Out:&Path) -> Result<usize, String> {
	let WaterDir = Dictionary.parent().unwrap_or(Path::new("."));

	With_Policy(Model, Dictionary, WaterDir, None, Out)
}

/// Writes the synthetic extension package using an explicit policy path when
/// given, otherwise `<WaterDir>/policy.json`.
pub fn With_Policy(
	Model:&Model,

	Dictionary:&Path,

	WaterDir:&Path,

	Policy:Option<&Path>,

	Out:&Path,
) -> Result<usize, String> {
	let Dictionary_Text = WaterCore::File::Read(Dictionary)
		.map_err(|_| "Dictionary_Missing".to_string())?;

	let Synthetic = Text_Of(Model)?;

	let Package = Package_Of(Model)?;

	let Surfaces = crate::Build::Read_Policy(WaterDir, Policy)?;

	let Combined = format!("{}\n\n{}\n", crate::Extension::Text, Synthetic);

	WaterCore::File::Ensure(Out)?;

	WaterCore::File::Write(&Out.join("extension.js"), &Combined)?;

	WaterCore::File::Write(&Out.join("dictionary.json"), &Dictionary_Text)?;

	WaterCore::JSON::Write(&Out.join("package.json"), &Package)?;

	crate::Build::Write_Policy_Data(Out, &Surfaces)?;

	Ok(Languages_Methods(Model).len())
}

/// Returns the exact `languages.register*Provider` methods from the schema, in
/// schema order.
pub fn Languages_Methods(Model:&Model) -> Vec<&Method> {
	Model
		.Methods
		.iter()
		.filter(|Method| {
			Method.Namespace == "languages"
				&& Method.Name.starts_with("register")
				&& Method.Name.ends_with("Provider")
		})
		.collect()
}

/// Builds the generated `package.json` value from schema facts.
pub fn Package_Of(Model:&Model) -> Result<serde_json::Value, String> {
	let Methods = Languages_Methods(Model);

	if Methods.is_empty() {
		return Err("Schema_Has_No_Languages_Methods".to_string());
	}

	let mut Commands:Vec<serde_json::Value> = vec![
		serde_json::json!({
			"command": "waterProbe.fuzz",
			"title": "Water Probe: Fuzz surfaces"
		}),
		serde_json::json!({
			"command": "waterProbe.find",
			"title": "Water Probe: Fuzzy find surfaces"
		}),
		serde_json::json!({
			"command": "waterProbe.ui",
			"title": "Water Probe: Drive UI surfaces"
		}),
	];

	for Method in &Methods {
		Commands.push(serde_json::json!({
			"command": format!("waterProbe.call.{}", Method.Name),
			"title": format!("Water Probe: Call {}", Method.Name)
		}));
	}

	Ok(serde_json::json!({
		"activationEvents": ["*"],
		"contributes": {
			"commands": Commands,
			"languages": [
				{
					"aliases": ["Water Probe"],
					"extensions": [".waterprobe"],
					"id": "water-probe"
				}
			]
		},
		"description": "Procedural reverse probe: schema-derived synthetic VS Code surface calls",
		"displayName": "Water Probe",
		"engines": { "vscode": "^1.80.0" },
		"main": "./extension.js",
		"name": "water-probe",
		"publisher": "water",
		"version": "0.1.0"
	}))
}

/// Builds the generated `extension.js` text (the Rest-compiled base plus the
/// schema-derived synthetic section).
pub fn Text_Of(Model:&Model) -> Result<String, String> {
	let Methods = Languages_Methods(Model);

	if Methods.is_empty() {
		return Err("Schema_Has_No_Languages_Methods".to_string());
	}

	let mut Out = String::new();

	Out.push_str(
		"// Generated by Extension::Synthetic from WaterSchema::Model facts.\n",
	);

	Out.push_str(
		"// Schema-derived call sites: exact VS Code \
		 languages.register*Provider names.\n\n",
	);

	Out.push_str(HELPERS);

	Out.push_str(&Provider_Factory());

	for Method in &Methods {
		let Params = Params(Method)?;

		let Args:Vec<String> =
			Params.iter().map(Sample_Arg).collect::<Vec<String>>();

		let Call =
			format!("VSCode.languages.{}({})", Method.Name, Args.join(", "));

		Out.push_str(&format!(
			"function __WaterSynthetic_{}() {{\n	return {};\n}}\n\n",
			Method.Name, Call
		));
	}

	Out.push_str("const __WaterSyntheticMethods = [\n");

	for Method in &Methods {
		Out.push_str(&format!("	\"{}\",\n", Method.Name));
	}

	Out.push_str("];\n\n");

	Out.push_str("const __WaterSyntheticCalls = {\n");

	for Method in &Methods {
		Out.push_str(&format!(
			"	{}: __WaterSynthetic_{},\n",
			Method.Name, Method.Name
		));
	}

	Out.push_str("};\n\n");

	Out.push_str("function __WaterSyntheticCommands() {\n");

	Out.push_str("	const Commands = [];\n");

	for Method in &Methods {
		Out.push_str(&format!(
			"\tCommands.push(VSCode.commands.registerCommand(\"waterProbe.\
			 call.{}\", () => \
			 __WaterSyntheticCall(\"VSCodeAPI/languages/{}\", \
			 __WaterSyntheticCalls.{})));\n",
			Method.Name, Method.Name, Method.Name
		));
	}

	Out.push_str("\treturn Commands;\n}\n\n");

	Out.push_str(RUN);

	Out.push_str(WRAPPER);

	Ok(Out)
}

/// One parsed parameter of a schema method signature.
struct Param {
	#[allow(dead_code)]
	Name:String,

	Type:String,

	#[allow(dead_code)]
	Optional:bool,

	Rest:bool,
}

/// Parses a method signature into its top-level parameters.
fn Params(Method:&Method) -> Result<Vec<Param>, String> {
	let Signature = Method.Signature.as_str();

	let Some(Open) = Signature.find('(') else {
		return Err(format!(
			"method `{}` signature has no parameter list: {}",
			Method.Name, Signature
		));
	};

	let mut Depth = 0usize;

	let mut Close = None;

	for (Index, Character) in Signature.char_indices().skip(Open) {
		match Character {
			'(' => Depth += 1,

			')' => {
				Depth -= 1;

				if Depth == 0 {
					Close = Some(Index);

					break;
				}
			},

			_ => {},
		}
	}

	let Some(Close) = Close else {
		return Err(format!(
			"method `{}` signature has unbalanced parentheses: {}",
			Method.Name, Signature
		));
	};

	let Inner = &Signature[Open + 1..Close];

	let mut Out:Vec<Param> = Vec::new();

	for Part in Split_Top_Level(Inner) {
		let Part = Part.trim();

		if Part.is_empty() {
			continue;
		}

		Out.push(Parse_Param(Part, &Method.Name)?);
	}

	Ok(Out)
}

/// Splits a parameter list on top-level commas.
fn Split_Top_Level(Text:&str) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	let mut Start = 0usize;

	let mut Angle = 0i32;

	let mut Paren = 0i32;

	let mut Bracket = 0i32;

	let mut Brace = 0i32;

	for (Index, Character) in Text.char_indices() {
		match Character {
			'<' => Angle += 1,

			'>' => Angle -= 1,

			'(' => Paren += 1,

			')' => Paren -= 1,

			'[' => Bracket += 1,

			']' => Bracket -= 1,

			'{' => Brace += 1,

			'}' => Brace -= 1,

			',' if Angle == 0 && Paren == 0 && Bracket == 0 && Brace == 0 => {
				Out.push(Text[Start..Index].to_string());

				Start = Index + 1;
			},

			_ => {},
		}
	}

	Out.push(Text[Start..].to_string());

	Out
}

/// Parses one parameter (`[name][?]: type`, optionally prefixed with `...`).
fn Parse_Param(Part:&str, Method:&str) -> Result<Param, String> {
	let (Rest, Body) = match Part.strip_prefix("...") {
		Some(Stripped) => (true, Stripped.trim()),

		None => (false, Part),
	};

	let Some(Colon) = Body.find(':') else {
		return Err(format!(
			"method `{Method}` parameter `{Part}` has no type"
		));
	};

	let Left = Body[..Colon].trim();

	let Type = Body[Colon + 1..].trim().to_string();

	let (Optional, Name) = match Left.strip_suffix('?') {
		Some(Stripped) => (true, Stripped.trim().to_string()),

		None => (false, Left.to_string()),
	};

	if Name.is_empty() || Type.is_empty() {
		return Err(format!(
			"method `{Method}` parameter `{Part}` is incomplete"
		));
	}

	Ok(Param { Name, Type, Optional, Rest })
}

/// Derives a JS sample argument expression from a parameter's schema type.
fn Sample_Arg(Param:&Param) -> String {
	let Type = Param.Type.as_str();

	if Param.Rest {
		if Type.contains("string") {
			return "...[\".\"]".to_string();
		}

		return "...[]".to_string();
	}

	if Type.contains("DocumentSelector") {
		return "\"*\"".to_string();
	}

	if Type.contains("Metadata") {
		return "{}".to_string();
	}

	if Type.contains("SemanticTokensLegend") {
		return "{ tokenTypes: [], tokenModifiers: [] }".to_string();
	}

	if Type.contains("Provider") {
		return format!("__WaterSyntheticProvider({})", Json_String(Type));
	}

	if Type.contains("string[]") {
		return "[\".\"]".to_string();
	}

	if Type.contains("string") {
		return "\".\"".to_string();
	}

	if Type.contains("Uri") {
		return "__WaterSyntheticUri()".to_string();
	}

	if Type.contains("Position") {
		return "__WaterSyntheticPosition()".to_string();
	}

	if Type.contains("Range") {
		return "__WaterSyntheticRange()".to_string();
	}

	if Type.contains("Location") {
		return "__WaterSyntheticLocation()".to_string();
	}

	if Type.contains("boolean") {
		return "false".to_string();
	}

	if Type.contains("number") {
		return "0".to_string();
	}

	"undefined".to_string()
}

/// JSON-encodes a string for generated JavaScript.
fn Json_String(Text:&str) -> String {
	serde_json::to_string(Text).unwrap_or_else(|_| "\"\"".to_string())
}

/// Emits the provider factory from the provider type table.
fn Provider_Factory() -> String {
	let mut Out = String::new();

	Out.push_str(
		r#"function __WaterSyntheticProvider(TypeName) {
	const Provider = {};
	const Define = (Name, Value) => {
		Provider[Name] = function () {
			return Promise.resolve(Value);
		};
	};
	switch (TypeName) {
"#,
	);

	for (Provider, Methods) in PROVIDER_METHODS {
		Out.push_str(&format!("\t\tcase \"vscode.{Provider}\":\n"));

		for (Method, Value) in *Methods {
			Out.push_str(&format!("\t\t\tDefine(\"{Method}\", {Value});\n"));
		}

		Out.push_str("\t\t\tbreak;\n");
	}

	Out.push_str(
		r#"
		default:
			break;
	}
	if (Object.keys(Provider).length === 0) {
		return new Proxy(Provider, {
			get(Base, Key) {
				if (typeof Key !== "string") return Base[Key];
				if (Key === "then") return undefined;
				if (
					Key.indexOf("provide") === 0 ||
					Key.indexOf("prepare") === 0 ||
					Key.indexOf("resolve") === 0
				) {
					return function () {
						return Promise.resolve([]);
					};
				}
				return Base[Key];
			},
		});
	}
	return Provider;
}

"#,
	);

	Out
}

/// Minimal provider methods and resolved sample values for each exact VS Code
/// provider type appearing in schema signatures.
const PROVIDER_METHODS:&[(&str, &[(&str, &str)])] = &[
	("CodeActionProvider", &[("provideCodeActions", "[]")]),
	("DocumentPasteEditProvider", &[("provideDocumentPasteEdits", "[]")]),
	("CodeLensProvider", &[("provideCodeLenses", "[]")]),
	("DefinitionProvider", &[("provideDefinition", "[]")]),
	("DeclarationProvider", &[("provideDeclaration", "[]")]),
	("ImplementationProvider", &[("provideImplementation", "[]")]),
	("TypeDefinitionProvider", &[("provideTypeDefinition", "[]")]),
	("HoverProvider", &[("provideHover", "{ contents: [] }")]),
	(
		"EvaluatableExpressionProvider",
		&[("provideEvaluatableExpression", "undefined")],
	),
	("InlineValuesProvider", &[("provideInlineValues", "[]")]),
	("DocumentHighlightProvider", &[("provideDocumentHighlights", "[]")]),
	(
		"MultiDocumentHighlightProvider",
		&[("provideMultiDocumentHighlights", "new Map()")],
	),
	(
		"LinkedEditingRangeProvider",
		&[("provideLinkedEditingRanges", "{ ranges: [] }")],
	),
	("ReferenceProvider", &[("provideReferences", "[]")]),
	(
		"RenameProvider",
		&[("provideRenameEdits", "__WaterSyntheticWorkspaceEdit()")],
	),
	("NewSymbolNamesProvider", &[("provideNewSymbolNames", "[]")]),
	("DocumentSymbolProvider", &[("provideDocumentSymbols", "[]")]),
	("StructuralDiffProvider", &[("provideStructuralDiff", "[]")]),
	("WorkspaceSymbolProvider", &[("provideWorkspaceSymbols", "[]")]),
	(
		"DocumentFormattingEditProvider",
		&[("provideDocumentFormattingEdits", "[]")],
	),
	(
		"DocumentRangeFormattingEditProvider",
		&[("provideDocumentRangeFormattingEdits", "[]")],
	),
	("OnTypeFormattingEditProvider", &[("provideOnTypeFormattingEdits", "[]")]),
	(
		"DocumentSemanticTokensProvider",
		&[("provideDocumentSemanticTokens", "{ data: new Uint32Array(0) }")],
	),
	(
		"DocumentRangeSemanticTokensProvider",
		&[(
			"provideDocumentRangeSemanticTokens",
			"{ data: new Uint32Array(0) }",
		)],
	),
	(
		"SignatureHelpProvider",
		&[(
			"provideSignatureHelp",
			"{ signatures: [], activeSignature: 0, activeParameter: 0 }",
		)],
	),
	(
		"CompletionItemProvider",
		&[("provideCompletionItems", "{ items: [], isIncomplete: false }")],
	),
	(
		"InlineCompletionItemProvider",
		&[("provideInlineCompletionItems", "{ items: [] }")],
	),
	("DocumentLinkProvider", &[("provideDocumentLinks", "[]")]),
	(
		"DocumentColorProvider",
		&[("provideDocumentColors", "[]"), ("provideColorPresentations", "[]")],
	),
	("FoldingRangeProvider", &[("provideFoldingRanges", "[]")]),
	("SelectionRangeProvider", &[("provideSelectionRanges", "[]")]),
	(
		"CallHierarchyProvider",
		&[
			("prepareCallHierarchy", "undefined"),
			("provideCallHierarchyIncomingCalls", "[]"),
			("provideCallHierarchyOutgoingCalls", "[]"),
		],
	),
	(
		"TypeHierarchyProvider",
		&[
			("prepareTypeHierarchy", "undefined"),
			("provideTypeHierarchySubtypes", "[]"),
			("provideTypeHierarchySupertypes", "[]"),
		],
	),
	("InlayHintsProvider", &[("provideInlayHints", "[]")]),
	("DocumentDropEditProvider", &[("provideDocumentDropEdits", "[]")]),
];

/// Shared generated helper functions (samples, recording, call runner).
const HELPERS:&str = r#"function __WaterSyntheticDescribe(Error) {
	if (!Error) return "";
	return Error && Error.message ? String(Error.message).slice(0, 160) : String(Error).slice(0, 160);
}

function __WaterSyntheticUri() {
	return VSCode.Uri.parse("file:///water/synthetic.ts");
}

function __WaterSyntheticPosition() {
	return new VSCode.Position(0, 0);
}

function __WaterSyntheticRange() {
	return new VSCode.Range(0, 0, 0, 0);
}

function __WaterSyntheticLocation() {
	return new VSCode.Location(__WaterSyntheticUri(), __WaterSyntheticPosition());
}

function __WaterSyntheticWorkspaceEdit() {
	if (typeof VSCode.WorkspaceEdit === "function") {
		return new VSCode.WorkspaceEdit();
	}
	return { changes: {} };
}

"#;

/// Generated call runner and recorder.
const RUN:&str = r#"async function __WaterSyntheticCall(Surface, Invoke) {
	const Result = { DurationMS: 0, Error: "", Ok: false, Surface: Surface };
	const Start = Date.now();
	try {
		const Value = Invoke();
		if (Value && typeof Value.then === "function") {
			await Promise.race([
				Value.then(() => undefined, () => undefined),
				new Promise((Resolve) => setTimeout(Resolve, 250)),
			]);
		}
		Result.Ok = true;
	} catch (Error) {
		Result.Error = __WaterSyntheticDescribe(Error);
	}
	Result.DurationMS = Date.now() - Start;
	__WaterSyntheticRecord(Result.Surface, Result.Ok, Result.Error, Result.DurationMS);
	return Result;
}

function __WaterSyntheticRecord(Surface, Ok, ErrorText, DurationMS) {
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

async function __WaterSyntheticRun() {
	const Results = [];
	for (const Method of __WaterSyntheticMethods) {
		const Caller = __WaterSyntheticCalls[Method];
		Results.push(await __WaterSyntheticCall("VSCodeAPI/languages/" + Method, Caller));
	}
	const Summary = {
		failed: Results.filter((Item) => !Item.Ok).length,
		ok: Results.filter((Item) => Item.Ok).length,
		results: Results,
		total: Results.length,
	};
	console.log("[WaterSynthetic]", JSON.stringify({ failed: Summary.failed, ok: Summary.ok, total: Summary.total }));
	return Summary;
}

"#;

/// Generated activation wrapper preserving the Rest-compiled base activate.
const WRAPPER:&str = r#"const __WaterSyntheticBaseActivate = exports.activate;
exports.activate = function (Context) {
	if (typeof __WaterSyntheticBaseActivate === "function") {
		__WaterSyntheticBaseActivate(Context);
	}
	if (Context && Context.subscriptions) {
		Context.subscriptions.push(...__WaterSyntheticCommands());
	}
	setTimeout(() => {
		__WaterSyntheticRun().catch(() => undefined);
	}, 3000);
};
"#;
