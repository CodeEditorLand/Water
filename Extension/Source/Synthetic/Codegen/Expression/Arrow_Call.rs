//! # LibraryExtension::Synthetic::Codegen::Expression::Arrow_Call: Arrow Call
//!
//! ## Contract
//!
//! - Leaf `Arrow_Call` of `LibraryExtension::Synthetic::Codegen::Expression`;
//!   the parent router contract applies.

/// Builds one zero-parameter arrow function with a call expression body.
pub(in crate::Synthetic::Codegen) fn Fn<'a>(
	Callee:Expression<'a>,

	Arguments:oxc_allocator::Vec<'a, Argument<'a>>,

	Allocator:&'a Allocator,
) -> Expression<'a> {

	let Builder = AstBuilder::new(Allocator);

	let Body = ArrowFunctionBody::new_call_expression(
		SPAN, Callee, None, Arguments, false, &Builder,
	);

	let Params = FormalParameters::boxed(
		SPAN,

		FormalParameterKind::ArrowFormalParameters,

		{
			let Eliminated:oxc_allocator::Vec<'a, FormalParameter<'a>> =
				oxc_allocator::Vec::new_in(&Builder);

			Eliminated
		},

		None,

		&Builder,
	);

	Expression::new_arrow_function_expression(
		SPAN, false, None, Params, None, Body, &Builder,
	)
}

use oxc_allocator::Allocator;

use oxc_ast::{
	ast::{
		Argument,
		ArrowFunctionBody,
		Expression,
		FormalParameter,
		FormalParameterKind,
		FormalParameters,
	},
	builder::AstBuilder,
};

use oxc_span::SPAN;
