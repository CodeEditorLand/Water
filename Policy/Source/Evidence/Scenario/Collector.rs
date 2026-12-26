//! # Policy::Evidence::Scenario::Collector: Collector
//!
//! ## Contract
//!
//! - Leaf `Collector` of `Policy::Evidence::Scenario`; the parent router
//!   contract applies.

pub(in crate::Evidence::Scenario) struct Struct<'a> {

	/// Source text the spans index into.
	pub(in crate::Evidence::Scenario) Text:&'a str,

	/// Collected rows without file paths.
	pub(in crate::Evidence::Scenario) Rows:Vec<Scenario>,
}

pub mod Add;

pub mod ImplVisit;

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

use crate::{
	Evidence::Scenario::{
		Callee::Fn as Callee,
		Collect_Program::Fn as Collect_Program,
		First_Title::Fn as First_Title,
		Scenario::Struct as Scenario,
		Template_Title::Fn as Template_Title,
	},
	Test_Source,
};
