//! # Policy::Evidence::Corroborate::Fn: Fn
//!
//! ## Contract
//!
//! - Leaf `Fn` of `Policy::Evidence::Corroborate`; the parent router contract applies.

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
use crate::Test_Source;
use crate::Evidence::Corroborate::Interactive::Const as Interactive;
use crate::Evidence::Corroborate::Evidence::Struct as Evidence;
use crate::Evidence::Corroborate::Collect_Program::Fn as Collect_Program;
use crate::Evidence::Corroborate::Collector::Struct as Collector;
use crate::Evidence::Corroborate::Callee_Name::Fn as Callee_Name;
