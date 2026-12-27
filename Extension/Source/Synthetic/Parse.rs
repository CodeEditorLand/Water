//! # LibraryExtension::Synthetic::Parse: schema parameters and sample arguments
//!
//! ## Contract
//!
//! - `Params(<Method>) -> Result<&[Method_Param], String>` validates and
//!   returns the structured `Schema::Schema::Shape::Method::Struct::Params`
//!   rows, parsed by the schema from the OXC AST, in source order; no signature
//!   tokenizer and no local parameter copy run here.
//! - `Sample_Arg` and `API_Arg` build OXC `Argument` AST nodes from schema
//!   types, falling back to `undefined`.
//! - `MUST` keep every sample argument as an OXC AST node so the code generator
//!   renders it through `oxc_codegen` (mechanism: `Expression`/`Argument`).
//! - Refuses a parameter with an empty name or an empty type (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Type matching is substring-based, not a full TypeScript type checker.
//! - Optional parameters still receive a sample argument; only a rest parameter
//!   becomes a spread argument.

pub(super) mod API_Arg;

mod Sample_Type;

pub(super) mod Sample_Arg;

/// Validates and returns the structured schema method parameters.
///
/// # Errors
///
/// Returns an error naming the method when a parameter has an empty name or
/// type.
pub(super) fn Params(Method:&Method) -> Result<&[Method_Param], String> {
	for Each in &Method.Params {
		if Each.Name.is_empty() || Each.Type.is_empty() {
			return Err(format!(
				"method `{}` parameter `{}` is incomplete",
				Method.Name, Each.Name
			));
		}
	}

	Ok(&Method.Params)
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::{
	ast::{
		Argument,
		ArrayExpressionElement,
		Expression,
		ObjectPropertyKind,
		PropertyKey,
	},
	builder::AstBuilder,
};
use Syntactic::TypeScript::Oxc::SPAN;
use Schema::Schema::Shape::{
	API_Param::Struct as API_Param,
	Method::Struct as Method,
	Method_Param::Struct as Method_Param,
};
