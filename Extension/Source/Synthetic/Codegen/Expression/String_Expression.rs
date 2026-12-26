//! # LibraryExtension::Synthetic::Codegen::Expression::String_Expression: String Expression
//!
//! ## Contract
//!
//! - Leaf `String_Expression` of
//!   `LibraryExtension::Synthetic::Codegen::Expression`; the parent router
//!   contract applies.

/// Builds one string literal expression.
pub(in crate::Synthetic::Codegen) fn Fn<'a>(
	Text:&str,

	Allocator:&'a Allocator,
) -> Expression<'a> {

	let Builder = AstBuilder::new(Allocator);

	Expression::new_string_literal(
		SPAN,

		Allocator.alloc_str(Text),

		None,

		&Builder,
	)
}

use oxc_allocator::Allocator;

use oxc_ast::{ast::Expression, builder::AstBuilder};

use oxc_span::SPAN;
