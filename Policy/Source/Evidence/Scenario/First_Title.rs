//! # Policy::Evidence::Scenario::First_Title: First_Title
//!
//! ## Contract
//!
//! - Leaf `First_Title` of `Policy::Evidence::Scenario`; the parent router
//!   contract applies.

pub(in crate::Evidence::Scenario) fn Fn(
	Call:&CallExpression<'_>,
) -> Option<String> {
	match Call.arguments.first()? {
		Argument::StringLiteral(Literal) => {
			Literal.value.as_str().map(|Each| Each.to_string())
		},

		Argument::TemplateLiteral(Template) => Template_Title(Template),

		_ => None,
	}
}

use std::path::Path;

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Argument,
	CallExpression,
	Expression,
	Program,
	TemplateLiteral,
};
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::{GetSpan, Span};
use serde::{Deserialize, Serialize};

use crate::{
	Evidence::Scenario::{
		Callee::Fn as Callee,
		Collect_Program::Fn as Collect_Program,
		Collector::Struct as Collector,
		Scenario::Struct as Scenario,
		Template_Title::Fn as Template_Title,
	},
	Test_Source,
};
