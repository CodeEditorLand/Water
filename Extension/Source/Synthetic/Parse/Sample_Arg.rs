//! # LibraryExtension::Synthetic::Parse::Sample_Arg: sample method argument
//!
//! ## Contract
//!
//! - `Fn(Param, Allocator) -> Argument`: builds the sample argument expression
//!   for one method parameter, falling back to `undefined`; a rest parameter
//!   becomes a spread argument.
//!
//! ## Limits
//!
//! - Type matching is substring-based, not a full TypeScript type checker.

/// Builds the sample argument expression for one method parameter.
pub(in crate::Synthetic) fn Fn<'a>(
	Param:&Method_Param,

	Allocator:&'a Allocator,
) -> Argument<'a> {
	if Param.Rest {
		let Builder = AstBuilder::new(Allocator);

		let mut Elements:Syntactic::TypeScript::Oxc::Vec<'a, ArrayExpressionElement<'a>> =
			Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

		if Param.Type.contains("string") {
			Elements.push(ArrayExpressionElement::from(
				Expression::new_string_literal(
					SPAN,
					Allocator.alloc_str("."),
					None,
					&Builder,
				),
			));
		}

		let Array = Expression::new_array_expression(SPAN, Elements, &Builder);

		return Argument::new_spread_element(SPAN, Array, &Builder);
	}

	Argument::from(super::Sample_Type::Fn(&Param.Type, Allocator))
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::{
	ast::{Argument, ArrayExpressionElement, Expression},
	builder::AstBuilder,
};
use Syntactic::TypeScript::Oxc::SPAN;
use Schema::Schema::Shape::Method_Param::Struct as Method_Param;
