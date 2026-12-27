//! # LibraryExtension::Synthetic::Codegen::Expression::Call_Expression: Call Expression
//!
//! ## Contract
//!
//! - Leaf `Call_Expression` of
//!   `LibraryExtension::Synthetic::Codegen::Expression`; the parent router
//!   contract applies.

/// Builds one call expression `Callee(Arguments)`.
pub(in crate::Synthetic::Codegen) fn Fn<'a>(
	Callee:Expression<'a>,

	Arguments:Syntactic::TypeScript::Oxc::Vec<'a, Argument<'a>>,

	Allocator:&'a Allocator,
) -> Expression<'a> {
	let Builder = AstBuilder::new(Allocator);

	Expression::new_call_expression(
		SPAN, Callee, None, Arguments, false, &Builder,
	)
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::{
	ast::{Argument, Expression},
	builder::AstBuilder,
};
use Syntactic::TypeScript::Oxc::SPAN;
