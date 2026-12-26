//! # Policy::Evidence::Scenario::Template_Title: Template_Title
//!
//! ## Contract
//!
//! - Leaf `Template_Title` of `Policy::Evidence::Scenario`; the parent router
//!   contract applies.

pub(in crate::Evidence::Scenario) fn Fn(
	Template:&TemplateLiteral<'_>,
) -> Option<String> {

	if !Template.expressions.is_empty() || Template.quasis.len() != 1 {
		return None;
	}

	Template.quasis[0]
		.value
		.cooked
		.as_ref()
		.and_then(|Each| Each.as_str())
		.map(|Each| Each.to_string())
}

use std::path::Path;

use oxc_ast::ast::{
	Argument,
	CallExpression,
	Expression,
	Program,
	TemplateLiteral,
};

use oxc_ast_visit::{Visit, walk};

use oxc_span::{GetSpan, Span};

use serde::{Deserialize, Serialize};

use crate::{
	Evidence::Scenario::{
		Callee::Fn as Callee,
		Collect_Program::Fn as Collect_Program,
		Collector::Struct as Collector,
		First_Title::Fn as First_Title,
		Scenario::Struct as Scenario,
	},
	Test_Source,
};
