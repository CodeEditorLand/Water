//! # Policy::Evidence::Corroborate::Collect_Program: Collect_Program
//!
//! ## Contract
//!
//! - Leaf `Collect_Program` of `Policy::Evidence::Corroborate`; the parent
//!   router contract applies.

pub(crate) fn Fn<'a>(Text:&'a str, Program:&Program<'a>) -> Vec<Evidence> {
	let mut Collector = Collector { Text, Rows:Vec::new() };

	Syntactic::TypeScript::Traverse::Fn(Program, &mut Collector);

	Collector.Rows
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
		Collector::Struct as Collector,
		Evidence::Struct as Evidence,
		Interactive::Const as Interactive,
	},
	Test_Source,
};
