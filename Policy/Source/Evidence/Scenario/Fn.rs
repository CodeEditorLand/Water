//! # Policy::Evidence::Scenario::Fn: Fn
//!
//! ## Contract
//!
//! - Leaf `Fn` of `Policy::Evidence::Scenario`; the parent router contract
//!   applies.

pub fn Fn(Editor:&Path) -> Result<Vec<Scenario>, String> {
	crate::Tests::Scenarios::Fn(Editor)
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
