//! # LibraryExtension::Synthetic::Parse: schema parameters and sample arguments
//!
//! ## Contract
//!
//! - `Params(<Method>) -> Result<&[Method_Param], String>` validates and
//!   returns the structured `Schema::Schema::Method::Params` rows, parsed by
//!   the schema from the OXC AST, in source order; no signature tokenizer and
//!   no local parameter copy run here.
//! - `Sample_Arg` and `API_Arg` build OXC `Argument` AST nodes from schema
//!   types, falling back to `undefined`.
//! - `MUST` keep every sample argument as an OXC AST node so the code generator
//!   renders it through `oxc_codegen` (mechanism: `Expression`/`Argument`).
//! - Refuses a parameter with an empty name or an empty type (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Type matching is substring-based, not a full TypeScript type checker.
//! - Optional parameters still receive a sample argument; only a rest parameter
//!   becomes a spread argument.

use oxc_allocator::Allocator;
use oxc_ast::{
	ast::{
		Argument,
		ArrayExpressionElement,
		Expression,
		ObjectPropertyKind,
		PropertyKey,
	},
	builder::AstBuilder,
};
use oxc_span::SPAN;
use Schema::Schema::{API_Param, Method, Method_Param};

/// Validates and returns the structured schema method parameters.
///
/// # Errors
///
/// Returns an error naming the method when a parameter has an empty name or
/// type.
pub(super) fn Params(Method:&Method) -> Result<&[Method_Param], String> {
	for Each in &Method.Params {
		if Each.Name.is_empty() || Each.Type.is_empty() {
			return Err(format!(
				"method `{}` parameter `{}` is incomplete",
				Method.Name, Each.Name
			));
		}
	}

	Ok(&Method.Params)
}

/// Builds the sample argument expression for one method parameter.
pub(super) fn Sample_Arg<'a>(
	Param:&Method_Param,

	Allocator:&'a Allocator,
) -> Argument<'a> {
	if Param.Rest {
		let Builder = AstBuilder::new(Allocator);

		let mut Elements:oxc_allocator::Vec<'a, ArrayExpressionElement<'a>> =
			oxc_allocator::Vec::new_in(&Builder);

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

	Argument::from(Sample_Type(&Param.Type, Allocator))
}

/// Builds the sample argument expression for one API parameter.
pub(super) fn API_Arg<'a>(
	Param:&API_Param,

	Allocator:&'a Allocator,
) -> Argument<'a> {
	Argument::from(Sample_Type(&Param.Type, Allocator))
}

/// Builds a sample expression for a schema type text.
fn Sample_Type<'a>(Type:&str, Allocator:&'a Allocator) -> Expression<'a> {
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
		let Properties:oxc_allocator::Vec<'a, ObjectPropertyKind<'a>> =
			oxc_allocator::Vec::new_in(&Builder);

		return Expression::new_object_expression(SPAN, Properties, &Builder);
	}

	if Type.contains("SemanticTokensLegend") {
		let mut Properties:oxc_allocator::Vec<'a, ObjectPropertyKind<'a>> =
			oxc_allocator::Vec::new_in(&Builder);

		for Key in ["tokenTypes", "tokenModifiers"] {
			let Elements:oxc_allocator::Vec<'a, ArrayExpressionElement<'a>> =
				oxc_allocator::Vec::new_in(&Builder);

			let Value =
				Expression::new_array_expression(SPAN, Elements, &Builder);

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
		let mut Arguments:oxc_allocator::Vec<'a, Argument<'a>> =
			oxc_allocator::Vec::new_in(&Builder);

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
		let mut Elements:oxc_allocator::Vec<'a, ArrayExpressionElement<'a>> =
			oxc_allocator::Vec::new_in(&Builder);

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
		("Uri", "__WaterSyntheticUri"),
		("Position", "__WaterSyntheticPosition"),
		("Range", "__WaterSyntheticRange"),
		("Location", "__WaterSyntheticLocation"),
	] {
		if Type.contains(Needle) {
			let Arguments:oxc_allocator::Vec<'a, Argument<'a>> =
				oxc_allocator::Vec::new_in(&Builder);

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
