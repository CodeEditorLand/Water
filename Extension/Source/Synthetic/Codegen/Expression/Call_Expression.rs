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

	Arguments:oxc_allocator::Vec<'a, Argument<'a>>,

	Allocator:&'a Allocator,
) -> Expression<'a> {

	let Builder = AstBuilder::new(Allocator);

	Expression::new_call_expression(
		SPAN, Callee, None, Arguments, false, &Builder,
	)
}

use oxc_allocator::Allocator;

use oxc_ast::{
	ast::{Argument, Expression},
	builder::AstBuilder,
};

use oxc_span::SPAN;
