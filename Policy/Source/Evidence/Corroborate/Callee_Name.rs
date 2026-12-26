//! # Policy::Evidence::Corroborate::Callee_Name: Callee_Name
//!
//! ## Contract
//!
//! - Leaf `Callee_Name` of `Policy::Evidence::Corroborate`; the parent router
//!   contract applies.

pub(in crate::Evidence::Corroborate) fn Fn(
	Callee:&Expression<'_>,
) -> Option<String> {

	match Callee {
		Expression::Identifier(ID) => Some(ID.name.to_string()),

		Expression::StaticMemberExpression(Member) => {
			Some(Member.property.name.to_string())
		},

		_ => None,
	}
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
		Collect_Program::Fn as Collect_Program,
		Collector::Struct as Collector,
		Evidence::Struct as Evidence,
		Interactive::Const as Interactive,
	},
	Test_Source,
};
