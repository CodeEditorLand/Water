//! # Policy::Evidence::Scenario::Collector::Add: Add
//!
//! ## Contract
//!
//! - Leaf `Collector::Add` of `Policy::Evidence::Scenario`; the parent router
//!   contract applies.

impl<'a> Struct<'a> {
	pub(in crate::Evidence::Scenario) fn Add(
		&mut self,

		Kind:&str,

		Name:&str,

		Skip:bool,

		Only:bool,

		Span:Span,
	) {
		let Start = (Span.start as usize).min(self.Text.len());

		let End = (Span.end as usize).min(self.Text.len());

		let (Line, Column) = Test_Source::Position::Fn(self.Text, Start);

		self.Rows.push(Scenario {
			File:String::new(),
			Line,
			Column,
			Start:Span.start,
			End:Span.end,
			Kind:Kind.to_string(),
			Name:Name.to_string(),
			Skip,
			Only,
		});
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
