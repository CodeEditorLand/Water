//! # LibraryExtension::Synthetic::Codegen::Middle: Middle
//!
//! ## Contract
//!
//! - Leaf `Middle` of `LibraryExtension::Synthetic::Codegen`; the parent router
//!   contract applies.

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

	Ok(Render::Fn(Statements::Fn(Model, Methods, &Allocator)?, &Allocator))
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::{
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
use Syntactic::TypeScript::Oxc::Codegen::Codegen;
use Syntactic::TypeScript::Oxc::{SPAN, SourceType};
use Schema::Schema::Shape::{Method::Struct as Method, Model::Struct as Model};

use super::{Render, Statements};
