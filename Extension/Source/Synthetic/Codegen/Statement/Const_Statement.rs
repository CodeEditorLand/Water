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

	let mut Declarations:oxc_allocator::Vec<'a, VariableDeclarator<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	Declarations.push(Declarator);

	Statement::new_variable_declaration(
		SPAN,

		VariableDeclarationKind::Const,

		Declarations,

		false,

		&Builder,
	)
}

use oxc_allocator::Allocator;

use oxc_ast::{
	ast::{
		BindingPattern,
		Expression,
		Statement,
		VariableDeclarationKind,
		VariableDeclarator,
	},
	builder::AstBuilder,
};

use oxc_span::SPAN;
