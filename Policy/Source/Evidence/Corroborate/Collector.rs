//! # Policy::Evidence::Corroborate::Collector: Collector
//!
//! ## Contract
//!
//! - Leaf `Collector` of `Policy::Evidence::Corroborate`; the parent router contract applies.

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
use crate::Evidence::Corroborate::Callee_Name::Fn as Callee_Name;

pub(in crate::Evidence::Corroborate) struct Struct<'a> {
	/// Source text the spans index into.
	pub(in crate::Evidence::Corroborate) Text:&'a str,

	/// Collected rows without file paths.
	pub(in crate::Evidence::Corroborate) Rows:Vec<Evidence>,
}

pub mod Add;

pub mod ImplVisit;
