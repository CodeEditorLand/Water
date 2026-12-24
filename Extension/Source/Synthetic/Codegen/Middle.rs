//! # LibraryExtension::Synthetic::Codegen::Middle: Middle
//!
//! ## Contract
//!
//! - Leaf `Middle` of `LibraryExtension::Synthetic::Codegen`; the parent router contract applies.

use oxc_allocator::Allocator;
use oxc_ast::{
	ast::{
		Argument,
		ArrayExpressionElement,
		ArrowFunctionBody,
		BindingIdentifier,
		BindingPattern,
		Expression,
		FormalParameter,
		FormalParameterKind,
		FormalParameters,
		FunctionBody,
		FunctionType,
		ObjectPropertyKind,
		Program,
		PropertyKey,
		Statement,
		VariableDeclarationKind,
		VariableDeclarator,
	},
	builder::AstBuilder,
};
use oxc_codegen::Codegen;
use oxc_span::{SPAN, SourceType};
use Schema::Schema::Shape::Method::Struct as Method;
use Schema::Schema::Shape::Model::Struct as Model;

use super::{Render, Statements};

/// Renders the schema-derived middle section of `extension.js` through OXC.
///
/// # Errors
///
/// Returns an incomplete-parameter refusal from `Parse::Params`.
pub(in crate::Synthetic) fn Fn(
	Model:&Model,

	Methods:&[&Method],
) -> Result<String, String> {
	let Allocator = Allocator::default();

	let Built = Statements::Fn(Model, Methods, &Allocator)?;

	Ok(Render::Fn(Built, &Allocator))
}
