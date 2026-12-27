//! # LibraryExtension::Synthetic::Codegen::Statement::Expression_Statement: Expression Statement
//!
//! ## Contract
//!
//! - Leaf `Expression_Statement` of
//!   `LibraryExtension::Synthetic::Codegen::Statement`; the parent router
//!   contract applies.

/// Builds one expression statement.
pub(in crate::Synthetic::Codegen) fn Fn<'a>(
	Value:Expression<'a>,

	Allocator:&'a Allocator,
) -> Statement<'a> {
	let Builder = AstBuilder::new(Allocator);

	Statement::new_expression_statement(SPAN, Value, &Builder)
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::{
	ast::{Expression, Statement},
	builder::AstBuilder,
};
use Syntactic::TypeScript::Oxc::SPAN;
