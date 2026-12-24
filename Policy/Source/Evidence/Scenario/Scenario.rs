//! # Policy::Evidence::Scenario::Scenario: Scenario
//!
//! ## Contract
//!
//! - `Fn(<Editor>) -> Result<Vec<Scenario>, String>`: parses every `.ts` file
//!   under `<Editor>/src/vs/workbench/api/test` with Rest/OXC (once per file,
//!   shared with `Corroborate` via `Tests::For_File`) and records each
//!   `suite(...)`, `test(...)`, `suite.skip(...)`, `test.skip(...)`,
//!   `suite.only(...)` and `test.only(...)` call whose first argument is a
//!   string literal or an interpolation-free template literal, with exact byte
//!   spans, 1-based line/column, kind (`suite` or `test`) and flags.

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
use crate::Evidence::Scenario::Collect_Program::Fn as Collect_Program;
use crate::Evidence::Scenario::Collector::Struct as Collector;
use crate::Evidence::Scenario::Callee::Fn as Callee;
use crate::Evidence::Scenario::First_Title::Fn as First_Title;
use crate::Evidence::Scenario::Template_Title::Fn as Template_Title;

#[derive(
	Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// Path relative to the Editor root, with forward slashes.
	pub File:String,

	/// 1-based line of the span start.
	pub Line:usize,

	/// 1-based column of the span start.
	pub Column:usize,

	/// Byte offset span start.
	pub Start:u32,

	/// Byte offset span end.
	pub End:u32,

	/// `suite` or `test`.
	pub Kind:String,

	/// Literal suite or test title.
	pub Name:String,

	/// True for `.skip(...)`.
	pub Skip:bool,

	/// True for `.only(...)`.
	pub Only:bool,
}
