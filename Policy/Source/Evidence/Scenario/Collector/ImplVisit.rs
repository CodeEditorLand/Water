//! # Policy::Evidence::Scenario::Collector::ImplVisit: Impl
//!
//! ## Contract
//!
//! - Leaf `Collector::ImplVisit` of `Policy::Evidence::Scenario`; the parent
//!   router contract applies.

impl<'a> Visit<'a> for Struct<'a> {
	/// Records literal `suite` and `test` calls, including `.skip`/`.only`.
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if let Some((Kind, Skip, Only)) = Callee(&It.callee) {
			if let Some(Name) = First_Title(It) {
				self.Add(&Kind, &Name, Skip, Only, It.span);
			}
		}

		walk::walk_call_expression(self, It);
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
		First_Title::Fn as First_Title,
		Scenario::Struct as Scenario,
		Template_Title::Fn as Template_Title,
	},
	Test_Source,
};
use super::Struct;
