//! # Schema::Schema::API::Params: API function parameters
//!
//! ## What this is
//!
//! Reads the parameters of an API function, including a trailing rest
//! parameter marked optional.
//!
//! ## What it refuses
//!
//! - Nothing: returns the extracted parameter list.

use oxc_ast::ast::Function;
use oxc_span::GetSpan;

use super::super::API_Param;

pub fn Fn(Function:&Function<'_>, Text:&str) -> Vec<API_Param> {
	let mut Params:Vec<API_Param> = Vec::new();

	for Param in &Function.params.items {
		Params.push(API_Param {
			Name:super::Pattern_Name::Fn(&Param.pattern, Text),

			Type:Param
				.type_annotation
				.as_deref()
				.map(|Annotation| {
					super::super::Slice(Text, Annotation.type_annotation.span())
				})
				.unwrap_or_default(),

			Optional:Param.optional,
		});
	}

	if let Some(Rest) = &Function.params.rest {
		Params.push(API_Param {
			Name:super::Pattern_Name::Fn(&Rest.rest.argument, Text),

			Type:Rest
				.type_annotation
				.as_deref()
				.map(|Annotation| {
					super::super::Slice(Text, Annotation.type_annotation.span())
				})
				.unwrap_or_default(),

			// A rest parameter accepts zero or more arguments, so callers may
			// omit it.
			Optional:true,
		});
	}

	Params
}
