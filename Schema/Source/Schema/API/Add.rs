//! # Schema::Schema::API::Add: add one exported function
//!
//! ## What this is
//!
//! Adds one exported function declaration as an `API` entry with its params
//! and return type text.
//!
//! ## What it refuses
//!
//! - Anonymous function declarations: skipped.

use oxc_ast::ast::Function;
use oxc_span::GetSpan;

use super::Struct;

pub fn Fn(
	Namespace:&str,

	Function:&Function<'_>,

	Text:&str,

	Out:&mut Vec<Struct>,
) {
	let Some(Name) = &Function.id else {
		return;
	};

	let Params = super::Params::Fn(Function, Text);

	let Returns = Function
		.return_type
		.as_deref()
		.map(|Annotation| {
			super::super::Slice(Text, Annotation.type_annotation.span())
		})
		.unwrap_or_default();

	Out.push(Struct {
		Namespace:Namespace.to_string(),

		Name:Name.name.to_string(),

		Params,

		Returns,
	});
}
