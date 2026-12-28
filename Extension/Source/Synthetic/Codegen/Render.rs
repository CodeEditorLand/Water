//! # LibraryExtension::Synthetic::Codegen::Render: Render
//!
//! ## Contract
//!
//! - Leaf `Render` of `LibraryExtension::Synthetic::Codegen`; the parent router
//!   contract applies.

/// Renders the statement list as one CommonJS program through OXC.
pub(super) fn Fn<'a>(
	Statements:Vec<Statement<'a>>,

	Allocator:&'a Allocator,
) -> String {

	let Builder = AstBuilder::new(Allocator);

	let mut Body:Syntactic::TypeScript::Oxc::Vec<'a, Statement<'a>> =
		Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

	for Each in Statements {
		Body.push(Each);
	}

	let Comments:Syntactic::TypeScript::Oxc::Vec<
		'a,

		Syntactic::TypeScript::Oxc::Ast::ast::Comment,

	> = Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

	let Directives:Syntactic::TypeScript::Oxc::Vec<
		'a,

		Syntactic::TypeScript::Oxc::Ast::ast::Directive<'a>,

	> = Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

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

	Syntactic::TypeScript::Emit::Program::Fn(&Program)
}

use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::{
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
	},
	SPAN,
	SourceType,
};

use Schema::Schema::Shape::{Method::Struct as Method, Model::Struct as Model};
