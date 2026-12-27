//! # LibraryExtension::Synthetic::Codegen::Statement::Function_Declaration: Function Declaration
//!
//! ## Contract
//!
//! - Leaf `Function_Declaration` of
//!   `LibraryExtension::Synthetic::Codegen::Statement`; the parent router
//!   contract applies.

/// Builds one `function Name() { Body }` declaration.
pub(in crate::Synthetic::Codegen) fn Fn<'a>(
	Name:&str,

	Statements:Vec<Statement<'a>>,

	Allocator:&'a Allocator,
) -> Statement<'a> {
	let Builder = AstBuilder::new(Allocator);

	let Params = FormalParameters::boxed(
		SPAN,
		FormalParameterKind::FormalParameter,
		{
			let Eliminated:Syntactic::TypeScript::Oxc::Vec<'a, FormalParameter<'a>> =
				Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

			Eliminated
		},
		None,
		&Builder,
	);

	let mut Body_Statements:Syntactic::TypeScript::Oxc::Vec<'a, Statement<'a>> =
		Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

	for Each in Statements {
		Body_Statements.push(Each);
	}

	let Body = FunctionBody::boxed(
		SPAN,
		{
			let Eliminated:Syntactic::TypeScript::Oxc::Vec<'a, Syntactic::TypeScript::Oxc::Ast::ast::Directive<'a>> =
				Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

			Eliminated
		},
		Body_Statements,
		&Builder,
	);

	let ID = BindingIdentifier::new(SPAN, Allocator.alloc_str(Name), &Builder);

	Statement::new_function_declaration(
		SPAN,
		FunctionType::FunctionDeclaration,
		Some(ID),
		false,
		false,
		false,
		None,
		None,
		Params,
		None,
		Some(Body),
		&Builder,
	)
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::{
	ast::{
		BindingIdentifier,
		FormalParameter,
		FormalParameterKind,
		FormalParameters,
		FunctionBody,
		FunctionType,
		Statement,
	},
	builder::AstBuilder,
};
use Syntactic::TypeScript::Oxc::SPAN;
