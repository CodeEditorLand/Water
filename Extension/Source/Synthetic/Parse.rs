//! # LibraryExtension::Synthetic::Parse: method signature and sample arguments
//!
//! ## Contract
//!
//! - `Params` parses a method signature into top-level parameters, tracking
//!   nested `<>`, `()`, `[]` and `{}` depth.
//! - `Sample_Arg` and `API_Arg` derive JS sample expressions from schema types,
//!   falling back to `undefined`.
//! - `JSON_String` JSON-encodes text, falling back to `""`.
//!
//! ## Limits
//!
//! - Type matching is substring-based, not a full TypeScript parser.
//! - Only top-level parameters are parsed; nested signatures stay as type text.

use Schema::Schema::{API_Param, Method};

/// One parsed parameter of a schema method signature.
pub(super) struct Param {

	/// Parameter name as written in the signature (unused by `Sample_Arg`).
	#[allow(dead_code)]
	Name:String,

	/// Schema type text after the colon; drives `Sample_Arg`.
	Type:String,

	/// Whether the name ended with `?` (unused by `Sample_Arg`).
	#[allow(dead_code)]
	Optional:bool,

	/// Whether the parameter was prefixed with `...`.
	Rest:bool,
}

/// Parses a method signature into its top-level parameters.
pub(super) fn Params(Method:&Method) -> Result<Vec<Param>, String> {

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
///
/// Tracks `<...>`, `(...)`, `[...]` and `{...}` nesting; never refuses.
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
///
/// # Errors
///
/// Returns an error naming `Method` and `Part` when the parameter has no
/// colon, or an empty name or type.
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
pub(super) fn Sample_Arg(Param:&Param) -> String {

	Sample_Type(&Param.Type, Param.Rest)
}

/// Derives a JS sample argument expression from an API parameter's schema
/// type.
pub(super) fn API_Arg(Param:&API_Param) -> String {

	Sample_Type(&Param.Type, false)
}

/// Derives a JS sample argument expression from a schema type and rest flag.
fn Sample_Type(Type:&str, Rest:bool) -> String {

	if Rest {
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
		return format!("__WaterSyntheticProvider({})", JSON_String(Type));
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

/// JSON-encodes a string for generated JavaScript; falls back to `""` when
/// encoding fails.
pub(super) fn JSON_String(Text:&str) -> String {

	serde_json::to_string(Text).unwrap_or_else(|_| r#""""#.to_string())
}
