//! # Policy::Evidence::Scenario::Collect_Program: Collect_Program
//!
//! ## Contract
//!
//! - Leaf `Collect_Program` of `Policy::Evidence::Scenario`; the parent router
//!   contract applies.

pub(crate) fn Fn<'a>(Text:&'a str, Program:&Program<'a>) -> Vec<Scenario> {
	let mut Collector = Collector { Text, Rows:Vec::new() };

	Syntactic::TypeScript::Traverse::Fn(Program, &mut Collector);

	Collector.Rows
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
		Collector::Struct as Collector,
		First_Title::Fn as First_Title,
		Scenario::Struct as Scenario,
		Template_Title::Fn as Template_Title,
	},
	Test_Source,
};
