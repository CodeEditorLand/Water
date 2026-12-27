//! # LibraryExtension::Synthetic::Codegen::Expression::Member: Member
//!
//! ## Contract
//!
//! - Leaf `Member` of `LibraryExtension::Synthetic::Codegen::Expression`; the
//!   parent router contract applies.

/// Builds one static member expression `Object.Name`.
pub(in crate::Synthetic::Codegen) fn Fn<'a>(
	Object:Expression<'a>,

	Name:&str,

	Allocator:&'a Allocator,
) -> Expression<'a> {
	let Builder = AstBuilder::new(Allocator);

	let Property = Syntactic::TypeScript::Oxc::Ast::ast::IdentifierName::new(
		SPAN,
		Allocator.alloc_str(Name),
		&Builder,
	);

	Expression::new_static_member_expression(
		SPAN, Object, Property, false, &Builder,
	)
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::{ast::Expression, builder::AstBuilder};
use Syntactic::TypeScript::Oxc::SPAN;
