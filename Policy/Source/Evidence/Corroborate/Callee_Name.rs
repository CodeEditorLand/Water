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
		Collect_Program::Fn as Collect_Program,
		Collector::Struct as Collector,
		Evidence::Struct as Evidence,
		Interactive::Const as Interactive,
	},
	Test_Source,
};
