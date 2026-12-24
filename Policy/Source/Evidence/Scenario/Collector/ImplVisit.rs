//! # Policy::Evidence::Scenario::Collector::ImplVisit: Impl
//!
//! ## Contract
//!
//! - Leaf `Collector::ImplVisit` of `Policy::Evidence::Scenario`; the parent router contract applies.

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
use crate::Evidence::Scenario::First_Title::Fn as First_Title;
use crate::Evidence::Scenario::Template_Title::Fn as Template_Title;
use super::Struct;
