//! # Policy::Evidence::Corroborate::Fn: Fn
//!
//! ## Contract
//!
//! - Leaf `Fn` of `Policy::Evidence::Corroborate`; the parent router contract
//!   applies.

pub fn Fn(Editor:&Path) -> Result<Vec<Evidence>, String> {
	crate::Tests::Evidence::Fn(Editor)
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
