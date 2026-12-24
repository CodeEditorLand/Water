//! # Policy::Evidence::Scenario::Callee: Callee
//!
//! ## Contract
//!
//! - Leaf `Callee` of `Policy::Evidence::Scenario`; the parent router contract applies.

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
use crate::Evidence::Scenario::First_Title::Fn as First_Title;
use crate::Evidence::Scenario::Template_Title::Fn as Template_Title;

pub(in crate::Evidence::Scenario) fn Fn(Callee:&Expression<'_>) -> Option<(String, bool, bool)> {
	match Callee {
		Expression::Identifier(ID) => {
			let Name = ID.name.as_str();

			if Name == "suite" || Name == "test" {
				return Some((Name.to_string(), false, false));
			}

			None
		},

		Expression::StaticMemberExpression(Member) => {
			let Expression::Identifier(Object) = &Member.object else {
				return None;
			};

			let Kind = Object.name.as_str();

			if Kind != "suite" && Kind != "test" {
				return None;
			}

			match Member.property.name.as_str() {
				"skip" => Some((Kind.to_string(), true, false)),

				"only" => Some((Kind.to_string(), false, true)),

				_ => None,
			}
		},

		_ => None,
	}
}
