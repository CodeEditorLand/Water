//! # LibraryExtension::Synthetic::Codegen::Statement::Return_Statement: Return Statement
//!
//! ## Contract
//!
//! - Leaf `Return_Statement` of
//!   `LibraryExtension::Synthetic::Codegen::Statement`; the parent router
//!   contract applies.

/// Builds one `return Value;` statement.
pub(in crate::Synthetic::Codegen) fn Fn<'a>(
	Value:Expression<'a>,

	Allocator:&'a Allocator,
) -> Statement<'a> {
	let Builder = AstBuilder::new(Allocator);

	Statement::new_return_statement(SPAN, Some(Value), &Builder)
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::{
	ast::{Expression, Statement},
	builder::AstBuilder,
};
use Syntactic::TypeScript::Oxc::SPAN;
