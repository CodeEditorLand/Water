//! # LibraryExtension::Synthetic::Codegen::Expression::Array_Expression: Array Expression
//!
//! ## Contract
//!
//! - Leaf `Array_Expression` of
//!   `LibraryExtension::Synthetic::Codegen::Expression`; the parent router
//!   contract applies.

/// Builds one array expression from already-built elements.
pub(in crate::Synthetic::Codegen) fn Fn<'a>(
	Elements:oxc_allocator::Vec<'a, ArrayExpressionElement<'a>>,

	Allocator:&'a Allocator,
) -> Expression<'a> {

	let Builder = AstBuilder::new(Allocator);

	Expression::new_array_expression(SPAN, Elements, &Builder)
}

use oxc_allocator::Allocator;

use oxc_ast::{
	ast::{ArrayExpressionElement, Expression},
	builder::AstBuilder,
};

use oxc_span::SPAN;
