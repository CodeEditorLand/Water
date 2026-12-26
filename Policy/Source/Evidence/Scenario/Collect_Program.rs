//! # Policy::Evidence::Scenario::Collect_Program: Collect_Program
//!
//! ## Contract
//!
//! - Leaf `Collect_Program` of `Policy::Evidence::Scenario`; the parent router
//!   contract applies.

pub(crate) fn Fn<'a>(Text:&'a str, Program:&Program<'a>) -> Vec<Scenario> {

	let mut Collector = Collector { Text, Rows:Vec::new() };

	Collector.visit_program(Program);

	Collector.Rows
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
