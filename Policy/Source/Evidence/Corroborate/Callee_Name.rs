//! # Policy::Evidence::Corroborate::Callee_Name: Callee_Name
//!
//! ## Contract
//!
//! - Leaf `Callee_Name` of `Policy::Evidence::Corroborate`; the parent router contract applies.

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

pub(in crate::Evidence::Corroborate) fn Fn(Callee:&Expression<'_>) -> Option<String> {
	match Callee {
		Expression::Identifier(ID) => Some(ID.name.to_string()),

		Expression::StaticMemberExpression(Member) => {
			Some(Member.property.name.to_string())
		},

		_ => None,
	}
}
