//! # Policy::Evidence::Scenario::Collector: Collector
//!
//! ## Contract
//!
//! - Leaf `Collector` of `Policy::Evidence::Scenario`; the parent router contract applies.

use std::path::Path;
use oxc_ast::ast::{
	Argument,
	CallExpression,
	Expression,
	Program,
	TemplateLiteral,
};
use oxc_ast_visit::{Visit, walk};
use oxc_span::{GetSpan, Span};
use serde::{Deserialize, Serialize};
use crate::Test_Source;
use crate::Evidence::Scenario::Scenario::Struct as Scenario;
use crate::Evidence::Scenario::Collect_Program::Fn as Collect_Program;
use crate::Evidence::Scenario::Callee::Fn as Callee;
use crate::Evidence::Scenario::First_Title::Fn as First_Title;
use crate::Evidence::Scenario::Template_Title::Fn as Template_Title;

pub(in crate::Evidence::Scenario) struct Struct<'a> {
	/// Source text the spans index into.
	pub(in crate::Evidence::Scenario) Text:&'a str,

	/// Collected rows without file paths.
	pub(in crate::Evidence::Scenario) Rows:Vec<Scenario>,
}

pub mod Add;

pub mod ImplVisit;
