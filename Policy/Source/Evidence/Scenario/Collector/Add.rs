//! # Policy::Evidence::Scenario::Collector::Add: Add
//!
//! ## Contract
//!
//! - Leaf `Collector::Add` of `Policy::Evidence::Scenario`; the parent router contract applies.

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

impl<'a> Struct<'a> {
	pub(in crate::Evidence::Scenario) fn Add(&mut self, Kind:&str, Name:&str, Skip:bool, Only:bool, Span:Span) {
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
