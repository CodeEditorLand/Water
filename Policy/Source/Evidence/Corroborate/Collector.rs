//! # Policy::Evidence::Corroborate::Collector: Collector
//!
//! ## Contract
//!
//! - Leaf `Collector` of `Policy::Evidence::Corroborate`; the parent router
//!   contract applies.

pub(in crate::Evidence::Corroborate) struct Struct<'a> {
	/// Source text the spans index into.
	pub(in crate::Evidence::Corroborate) Text:&'a str,

	/// Collected rows without file paths.
	pub(in crate::Evidence::Corroborate) Rows:Vec<Evidence>,
}

pub mod Add;

pub mod ImplVisit;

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
		Evidence::Struct as Evidence,
		Interactive::Const as Interactive,
	},
	Test_Source,
};
