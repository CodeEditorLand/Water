//! # LibraryExtension::Synthetic::Codegen::Expression::Identifier: Identifier
//!
//! ## Contract
//!
//! - Leaf `Identifier` of `LibraryExtension::Synthetic::Codegen::Expression`;
//!   the parent router contract applies.

/// Builds one identifier expression.
pub(in crate::Synthetic::Codegen) fn Fn<'a>(
	Name:&str,

	Allocator:&'a Allocator,
) -> Expression<'a> {

	let Builder = AstBuilder::new(Allocator);

	Expression::new_identifier(SPAN, Allocator.alloc_str(Name), &Builder)
}

use oxc_allocator::Allocator;

use oxc_ast::{ast::Expression, builder::AstBuilder};

use oxc_span::SPAN;
