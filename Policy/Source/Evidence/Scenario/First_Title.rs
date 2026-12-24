//! # Policy::Evidence::Scenario::First_Title: First_Title
//!
//! ## Contract
//!
//! - Leaf `First_Title` of `Policy::Evidence::Scenario`; the parent router contract applies.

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
use crate::Test_Source;
use crate::Evidence::Scenario::Scenario::Struct as Scenario;
use crate::Evidence::Scenario::Collect_Program::Fn as Collect_Program;
use crate::Evidence::Scenario::Collector::Struct as Collector;
use crate::Evidence::Scenario::Callee::Fn as Callee;
use crate::Evidence::Scenario::Template_Title::Fn as Template_Title;

pub(in crate::Evidence::Scenario) fn Fn(Call:&CallExpression<'_>) -> Option<String> {
	match Call.arguments.first()? {
		Argument::StringLiteral(Literal) => {
			Literal.value.as_str().map(|Each| Each.to_string())
		},

		Argument::TemplateLiteral(Template) => Template_Title(Template),

		_ => None,
	}
}
