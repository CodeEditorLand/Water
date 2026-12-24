//! # LibraryExtension::Synthetic::Codegen::Render: Render
//!
//! ## Contract
//!
//! - Leaf `Render` of `LibraryExtension::Synthetic::Codegen`; the parent router contract applies.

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

/// Renders the statement list as one CommonJS program through OXC.
pub(super) fn Fn<'a>(
	Statements:Vec<Statement<'a>>,

	Allocator:&'a Allocator,
) -> String {
	let Builder = AstBuilder::new(Allocator);

	let mut Body:oxc_allocator::Vec<'a, Statement<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	for Each in Statements {
		Body.push(Each);
	}

	let Comments:oxc_allocator::Vec<'a, oxc_ast::ast::Comment> =
		oxc_allocator::Vec::new_in(&Builder);

	let Directives:oxc_allocator::Vec<'a, oxc_ast::ast::Directive<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	let Program = Program::new(
		SPAN,
		SourceType::cjs(),
		"",
		Comments,
		None,
		Directives,
		Body,
		&Builder,
	);

	Codegen::new().build(&Program).code
}
