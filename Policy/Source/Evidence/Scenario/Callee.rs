//! # Policy::Evidence::Scenario::Callee: Callee
//!
//! ## Contract
//!
//! - Leaf `Callee` of `Policy::Evidence::Scenario`; the parent router contract
//!   applies.

pub(in crate::Evidence::Scenario) fn Fn(
	Callee:&Expression<'_>,
) -> Option<(String, bool, bool)> {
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
		Collect_Program::Fn as Collect_Program,
		Collector::Struct as Collector,
		First_Title::Fn as First_Title,
		Scenario::Struct as Scenario,
		Template_Title::Fn as Template_Title,
	},
	Test_Source,
};
