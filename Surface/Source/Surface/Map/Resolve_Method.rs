//! # Surface::Surface::Map::Resolve_Method: resolve a register method
//!
//! ## Contract
//!
//! - `Fn(Field, Methods) -> Result<&Method, String>`: resolves the exact
//!   `languages.register*Provider` method for a schema field by exact register
//!   name, target, registry type argument, then unique suffix match.
//!
//! ## Limits
//!
//! - Refuses a field whose type argument cannot be derived or whose register
//!   method is absent or ambiguous.

/// Resolves the exact `languages.register*Provider` method for a schema field:
///
/// 1. `register` + upper-cased field name (`hoverProvider` ->
///    `registerHoverProvider`).
/// 2. A method whose `Target` contain that exact name (`codeActionProvider` ->
///    target `registerCodeActionProvider` -> method
///    `registerCodeActionsProvider`).
/// 3. `register` + the field's registry type argument (`completionProvider` /
///    `CompletionItemProvider` -> `registerCompletionItemProvider`).
/// 4. A method whose target or name ends with the field's registry type
///    argument (`linkProvider` / `LinkProvider` ->
///    `registerDocumentLinkProvider`).
pub(super) fn Fn<'a>(
	Field:&Field,

	Methods:&'a [Method],
) -> Result<&'a Method, String> {
	let Exact = super::Register_Name::Fn(&Field.Name);

	if let Some(Method) = Methods.iter().find(|Method| Method.Name == Exact) {
		return Ok(Method);
	}

	if let Some(Method) = Methods
		.iter()
		.find(|Method| Method.Target.iter().any(|Target| Target == &Exact))
	{
		return Ok(Method);
	}

	let Some(TypeArgument) = super::Type_Argument::Fn(&Field.Type) else {
		return Err(format!(
			"cannot derive provider type from schema field `{}` type `{}`",
			Field.Name, Field.Type
		));
	};

	let Register_Type = format!("register{TypeArgument}");

	if let Some(Method) = Methods.iter().find(|Method| {
		Method.Name == Register_Type
			|| Method.Target.iter().any(|Target| Target == &Register_Type)
	}) {
		return Ok(Method);
	}

	let Matches:Vec<&Method> = Methods
		.iter()
		.filter(|Method| {
			Method.Name.ends_with(TypeArgument)
				|| Method
					.Target
					.iter()
					.any(|Target| Target.ends_with(TypeArgument))
		})
		.collect();

	match Matches.len() {
		1 => Ok(Matches[0]),

		0 => {
			Err(format!(
				"schema has no register method for field `{}` (type `{}`)",
				Field.Name, Field.Type
			))
		},

		_ => {
			Err(format!(
				"schema has ambiguous register methods for field `{}` (type \
				 `{}`): {}",
				Field.Name,
				Field.Type,
				Matches
					.iter()
					.map(|Method| Method.Name.as_str())
					.collect::<Vec<_>>()
					.join(", ")
			))
		},
	}
}

use Schema::Schema::Shape::Field::Struct as Field;
use Schema::Schema::Shape::Method::Struct as Method;
