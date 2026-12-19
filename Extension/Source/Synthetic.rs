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
//! - `API.json`: the first-overload parameter map from `schema.json`'s `api`
//!   section, keyed `Namespace.Name`, loaded by `Extension.ts` to synthesize
//!   typed arguments for `VSCodeAPI/<ns>/<method>` fuzz surfaces.
//!
//! Every JavaScript helper/template fragment lives in a real `.ts` file under
//! `Extension/Synthetic/<Name>/<Name>.ts` and is compiled at build time by
//! `Compile::Probe!`; Rust only substitutes schema-derived placeholders.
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

/// Tracks the helper source so cargo rebuilds when it changes.
const _Helpers_Source:&str = include_str!("../Synthetic/Helpers/Helpers.ts");

/// Compiled `Synthetic/Helpers/Helpers.ts` (Rest, build time).
const Helpers_Text:&str = Compile::Probe!("Synthetic/Helpers/Helpers.ts");

/// Tracks the provider source so cargo rebuilds when it changes.
const _Provider_Source:&str = include_str!("../Synthetic/Provider/Provider.ts");

/// Compiled `Synthetic/Provider/Provider.ts` (Rest, build time).
const Provider_Text:&str = Compile::Probe!("Synthetic/Provider/Provider.ts");

/// Tracks the runner source so cargo rebuilds when it changes.
const _Run_Source:&str = include_str!("../Synthetic/Run/Run.ts");

/// Compiled `Synthetic/Run/Run.ts` (Rest, build time).
const Run_Text:&str = Compile::Probe!("Synthetic/Run/Run.ts");

/// Tracks the wrapper source so cargo rebuilds when it changes.
const _Wrapper_Source:&str = include_str!("../Synthetic/Wrapper/Wrapper.ts");

/// Compiled `Synthetic/Wrapper/Wrapper.ts` (Rest, build time).
const Wrapper_Text:&str = Compile::Probe!("Synthetic/Wrapper/Wrapper.ts");

/// Tracks the per-method call-site template so cargo rebuilds when it changes.
const _Method_Source:&str = include_str!("../Synthetic/Method/Method.ts");

/// Compiled `Synthetic/Method/Method.ts` (Rest, build time).
const Method_Text:&str = Compile::Probe!("Synthetic/Method/Method.ts");

/// Tracks the method-list template so cargo rebuilds when it changes.
const _Methods_Source:&str = include_str!("../Synthetic/Methods/Methods.ts");

/// Compiled `Synthetic/Methods/Methods.ts` (Rest, build time).
const Methods_Text:&str = Compile::Probe!("Synthetic/Methods/Methods.ts");

/// Tracks the calls-map template so cargo rebuilds when it changes.
const _Calls_Source:&str = include_str!("../Synthetic/Calls/Calls.ts");

/// Compiled `Synthetic/Calls/Calls.ts` (Rest, build time).
const Calls_Text:&str = Compile::Probe!("Synthetic/Calls/Calls.ts");

/// Tracks the commands template so cargo rebuilds when it changes.
const _Commands_Source:&str = include_str!("../Synthetic/Commands/Commands.ts");

/// Compiled `Synthetic/Commands/Commands.ts` (Rest, build time).
const Commands_Text:&str = Compile::Probe!("Synthetic/Commands/Commands.ts");

/// Tracks the command-push template so cargo rebuilds when it changes.
const _Command_Source:&str = include_str!("../Synthetic/Command/Command.ts");

/// Compiled `Synthetic/Command/Command.ts` (Rest, build time).
const Command_Text:&str = Compile::Probe!("Synthetic/Command/Command.ts");

/// Writes the synthetic extension package into `Out`.
///
/// Writes `extension.js` (Rest-compiled base + schema-derived calls),
/// `package.json` (schema-derived contributes), `dictionary.json`,
/// `FuzzSkip.json` and `API.json`. Returns the number of generated schema
/// method call sites.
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

	crate::Build::Write_API_Data(Out, Model)?;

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

	Out.push_str(Helpers_Text);

	Out.push_str(Provider_Text);

	for Method in &Methods {
		let mut Params = Params(Method)?;

		if let Some(API) = Model
			.API
			.iter()
			.find(|Entry| {
				Entry.Namespace == Method.Namespace && Entry.Name == Method.Name
			})
		{
			if Params.len() > API.Params.len() {
				Params.truncate(API.Params.len());
			}
		}

		let Args:Vec<String> =
			Params.iter().map(Sample_Arg).collect::<Vec<String>>();

		let Call = Method_Text
			.replace("WATERMETHOD", &Method.Name)
			.replace("WATERARGS", &Args.join(", "));

		Out.push_str(&Call);
	}

	let Method_Names:Vec<String> =
		Methods.iter().map(|Each| Json_String(&Each.Name)).collect();

	let Methods_Section = Methods_Text.replace(
		"WATERMETHODS",
		&Method_Names.join(", "),
	);

	Out.push_str(&Methods_Section);

	let Call_Entries:Vec<String> = Methods
		.iter()
		.map(|Each| {
			format!(
				"{}: __WaterSynthetic_{}",
				Each.Name, Each.Name
			)
		})
		.collect();

	let Calls_Section = Calls_Text.replace(
		"WATERCALLS",
		&Call_Entries.join(", "),
	);

	Out.push_str(&Calls_Section);

	let Command_Pushes:Vec<String> = Methods
		.iter()
		.map(|Each| Command_Text.replace("WATERMETHOD", &Each.Name))
		.collect();

	let Commands_Section = Commands_Text.replace(
		"WATERCOMMANDS",
		&Command_Pushes.join("\n"),
	);

	Out.push_str(&Commands_Section);

	Out.push_str(Run_Text);

	Out.push_str(Wrapper_Text);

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
		return r#""*""#.to_string();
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
		return r#"["."]"#.to_string();
	}

	if Type.contains("string") {
		return r#""""#.to_string();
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
	serde_json::to_string(Text).unwrap_or_else(|_| r#""""#.to_string())
}
