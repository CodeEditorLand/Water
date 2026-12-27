//! # LibraryExtension::Synthetic::Codegen::Statement::Const_Statement: Const Statement
//!
//! ## Contract
//!
//! - Leaf `Const_Statement` of
//!   `LibraryExtension::Synthetic::Codegen::Statement`; the parent router
//!   contract applies.

/// Builds one `const Name = Value;` statement.
pub(in crate::Synthetic::Codegen) fn Fn<'a>(
	Name:&str,

	Value:Expression<'a>,

	Allocator:&'a Allocator,
) -> Statement<'a> {
	let Builder = AstBuilder::new(Allocator);

	let ID = BindingPattern::new_binding_identifier(
		SPAN,
		Allocator.alloc_str(Name),
		&Builder,
	);

	let Declarator =
		VariableDeclarator::new(SPAN, ID, None, Some(Value), false, &Builder);

	let mut Declarations:Syntactic::TypeScript::Oxc::Vec<'a, VariableDeclarator<'a>> =
		Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

	Declarations.push(Declarator);

	Statement::new_variable_declaration(
		SPAN,
		VariableDeclarationKind::Const,
		Declarations,
		false,
		&Builder,
	)
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::{
	ast::{
		BindingPattern,
		Expression,
		Statement,
		VariableDeclarationKind,
		VariableDeclarator,
	},
	builder::AstBuilder,
};
use Syntactic::TypeScript::Oxc::SPAN;
