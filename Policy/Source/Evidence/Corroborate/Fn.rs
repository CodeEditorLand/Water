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
