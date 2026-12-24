//! # Policy::Evidence::Corroborate::Collector::Add: Add
//!
//! ## Contract
//!
//! - Leaf `Collector::Add` of `Policy::Evidence::Corroborate`; the parent router contract applies.

use std::path::Path;
use oxc_ast::ast::{
	CallExpression,
	Expression,
	IdentifierReference,
	Program,
	StaticMemberExpression,
	TSTypeName,
	TSTypeReference,
};
use oxc_ast_visit::{Visit, walk};
use oxc_span::{GetSpan, Span};
use serde::{Deserialize, Serialize};
use crate::Test_Source;
use crate::Evidence::Corroborate::Interactive::Const as Interactive;
use crate::Evidence::Corroborate::Evidence::Struct as Evidence;
use crate::Evidence::Corroborate::Collect_Program::Fn as Collect_Program;
use crate::Evidence::Corroborate::Collector::Struct as Collector;
use crate::Evidence::Corroborate::Callee_Name::Fn as Callee_Name;
use super::Struct;

impl<'a> Struct<'a> {
	pub(in crate::Evidence::Corroborate) fn Add(&mut self, Kind:&str, Name:&str, Span:Span) {
		let Start = (Span.start as usize).min(self.Text.len());

		let End = (Span.end as usize).min(self.Text.len());

	let Text = Test_Source::Collapsed::Fn(self.Text, Start, End);

	let (Line, Column) = Test_Source::Position::Fn(self.Text, Start);

		self.Rows.push(Evidence {
			File:String::new(),
			Line,
			Column,
			Start:Span.start,
			End:Span.end,
			Kind:Kind.to_string(),
			Name:Name.to_string(),
			Text,
		});
	}
}
