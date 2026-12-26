//! # LibraryExtension::Synthetic::Codegen::Expression::Object_Expression: Object Expression
//!
//! ## Contract
//!
//! - Leaf `Object_Expression` of
//!   `LibraryExtension::Synthetic::Codegen::Expression`; the parent router
//!   contract applies.

/// Builds one object expression from already-built properties.
pub(in crate::Synthetic::Codegen) fn Fn<'a>(
	Properties:oxc_allocator::Vec<'a, ObjectPropertyKind<'a>>,

	Allocator:&'a Allocator,
) -> Expression<'a> {

	let Builder = AstBuilder::new(Allocator);

	Expression::new_object_expression(SPAN, Properties, &Builder)
}

use oxc_allocator::Allocator;

use oxc_ast::{
	ast::{Expression, ObjectPropertyKind},
	builder::AstBuilder,
};

use oxc_span::SPAN;
