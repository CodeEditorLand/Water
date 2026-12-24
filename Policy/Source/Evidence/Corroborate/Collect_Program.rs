//! # Policy::Evidence::Corroborate::Collect_Program: Collect_Program
//!
//! ## Contract
//!
//! - Leaf `Collect_Program` of `Policy::Evidence::Corroborate`; the parent router contract applies.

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
use crate::Evidence::Corroborate::Collector::Struct as Collector;
use crate::Evidence::Corroborate::Callee_Name::Fn as Callee_Name;

pub(crate) fn Fn<'a>(
	Text:&'a str,
	Program:&Program<'a>,
) -> Vec<Evidence> {
	let mut Collector = Collector { Text, Rows:Vec::new() };

	Collector.visit_program(Program);

	Collector.Rows
}
