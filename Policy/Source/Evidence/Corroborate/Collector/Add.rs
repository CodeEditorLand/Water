//! # Policy::Evidence::Corroborate::Collector::Add: Add
//!
//! ## Contract
//!
//! - Leaf `Collector::Add` of `Policy::Evidence::Corroborate`; the parent
//!   router contract applies.

impl<'a> Struct<'a> {
	pub(in crate::Evidence::Corroborate) fn Add(
		&mut self,

		Kind:&str,

		Name:&str,

		Span:Span,
	) {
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

use std::path::Path;

use Syntactic::TypeScript::Oxc::Ast::ast::{
	CallExpression,
	Expression,
	IdentifierReference,
	Program,
	StaticMemberExpression,
	TSTypeName,
	TSTypeReference,
};
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::{GetSpan, Span};
use serde::{Deserialize, Serialize};

use crate::{
	Evidence::Corroborate::{
		Callee_Name::Fn as Callee_Name,
		Collect_Program::Fn as Collect_Program,
		Collector::Struct as Collector,
		Evidence::Struct as Evidence,
		Interactive::Const as Interactive,
	},
	Test_Source,
};
use super::Struct;
