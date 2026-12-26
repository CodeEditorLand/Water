//! # LibraryExtension::Synthetic::Codegen::Expression::Arguments_Of: Arguments Of
//!
//! ## Contract
//!
//! - Leaf `Arguments_Of` of `LibraryExtension::Synthetic::Codegen::Expression`;
//!   the parent router contract applies.

/// Converts expressions into call arguments.
pub(in crate::Synthetic::Codegen) fn Fn<'a>(
	Expressions:Vec<Expression<'a>>,

	Allocator:&'a Allocator,
) -> oxc_allocator::Vec<'a, Argument<'a>> {

	let Builder = AstBuilder::new(Allocator);

	let mut Arguments:oxc_allocator::Vec<'a, Argument<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	for Each in Expressions {
		Arguments.push(Argument::from(Each));
	}

	Arguments
}

use oxc_allocator::Allocator;

use oxc_ast::{
	ast::{Argument, Expression},
	builder::AstBuilder,
};
