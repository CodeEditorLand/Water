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

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::{ast::Expression, builder::AstBuilder};
use Syntactic::TypeScript::Oxc::SPAN;
