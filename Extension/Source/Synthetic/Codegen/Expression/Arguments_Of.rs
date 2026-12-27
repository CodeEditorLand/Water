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
) -> Syntactic::TypeScript::Oxc::Vec<'a, Argument<'a>> {
	let Builder = AstBuilder::new(Allocator);

	let mut Arguments:Syntactic::TypeScript::Oxc::Vec<'a, Argument<'a>> =
		Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

	for Each in Expressions {
		Arguments.push(Argument::from(Each));
	}

	Arguments
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::{
	ast::{Argument, Expression},
	builder::AstBuilder,
};
