//! # LibraryExtension::Synthetic::Parse::Sample_Type: sample expression by type
//!
//! ## Contract
//!
//! - `Fn(Type, Allocator) -> Expression`: builds a sample expression for a
//!   schema type text, falling back to `undefined`.
//!
//! ## Limits
//!
//! - Type matching is substring-based, not a full TypeScript type checker.

/// Builds a sample expression for a schema type text.
pub(super) fn Fn<'a>(Type:&str, Allocator:&'a Allocator) -> Expression<'a> {

	let Builder = AstBuilder::new(Allocator);

	if Type.contains("DocumentSelector") {
		return Expression::new_string_literal(
			SPAN,

			Allocator.alloc_str("*"),

			None,

			&Builder,
		);
	}

	if Type.contains("Metadata") {
		return Expression::new_object_expression(
			SPAN,

			{
				let Eliminated:Syntactic::TypeScript::Oxc::Vec<
					'a,
					ObjectPropertyKind<'a>,
				> = Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

				Eliminated
			},

			&Builder,
		);
	}

	if Type.contains("SemanticTokensLegend") {
		let mut Properties:Syntactic::TypeScript::Oxc::Vec<
			'a,

			ObjectPropertyKind<'a>,

		> = Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

		for Key in ["tokenTypes", "tokenModifiers"] {
			let Value = Expression::new_array_expression(
				SPAN,

				{
					let Eliminated:Syntactic::TypeScript::Oxc::Vec<
						'a,
						ArrayExpressionElement<'a>,
					> = Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

					Eliminated
				},

				&Builder,
			);

			Properties.push(ObjectPropertyKind::new_object_property(
				SPAN,

				PropertyKey::new_static_identifier(
					SPAN,

					Allocator.alloc_str(Key),

					&Builder,
				),

				Value,

				false,

				&Builder,
			));
		}

		return Expression::new_object_expression(SPAN, Properties, &Builder);
	}

	if Type.contains("Provider") {
		let mut Arguments:Syntactic::TypeScript::Oxc::Vec<'a, Argument<'a>> =
			Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

		Arguments.push(Argument::from(Expression::new_string_literal(
			SPAN,

			Allocator.alloc_str(Type),

			None,

			&Builder,
		)));

		let Callee = Expression::new_identifier(
			SPAN,

			Allocator.alloc_str("__WaterSyntheticProvider"),

			&Builder,
		);

		return Expression::new_call_expression(
			SPAN, Callee, None, Arguments, false, &Builder,
		);
	}

	if Type.contains("string[]") {
		let mut Elements:Syntactic::TypeScript::Oxc::Vec<
			'a,

			ArrayExpressionElement<'a>,

		> = Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

		Elements.push(ArrayExpressionElement::from(
			Expression::new_string_literal(
				SPAN,

				Allocator.alloc_str("."),

				None,

				&Builder,
			),
		));

		return Expression::new_array_expression(SPAN, Elements, &Builder);
	}

	if Type.contains("string") {
		return Expression::new_string_literal(
			SPAN,

			Allocator.alloc_str(""),

			None,

			&Builder,
		);
	}

	for (Needle, Helper) in [
		("Uri", "__WaterSyntheticURI"),

		("Position", "__WaterSyntheticPosition"),

		("Range", "__WaterSyntheticRange"),

		("Location", "__WaterSyntheticLocation"),
	] {
		if Type.contains(Needle) {
			let Arguments:Syntactic::TypeScript::Oxc::Vec<'a, Argument<'a>> =
				Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

			let Callee = Expression::new_identifier(
				SPAN,

				Allocator.alloc_str(Helper),

				&Builder,
			);

			return Expression::new_call_expression(
				SPAN, Callee, None, Arguments, false, &Builder,
			);
		}
	}

	if Type.contains("boolean") {
		return Expression::new_boolean_literal(SPAN, false, &Builder);
	}

	if Type.contains("number") {
		return Expression::new_numeric_literal(SPAN, 0.0, None, &Builder);
	}

	Expression::new_identifier(SPAN, Allocator.alloc_str("undefined"), &Builder)
}

use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::{
		ast::{
			Argument,
			ArrayExpressionElement,
			Expression,
			ObjectPropertyKind,
			PropertyKey,
		},
		builder::AstBuilder,
	},
	SPAN,
};
