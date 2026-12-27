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

use std::path::Path;

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Argument,
	CallExpression,
	Expression,
	Program,
	TemplateLiteral,
};
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::{GetSpan, Span};
use serde::{Deserialize, Serialize};

use crate::{
	Evidence::Scenario::{
		Callee::Fn as Callee,
		Collect_Program::Fn as Collect_Program,
		Collector::Struct as Collector,
		First_Title::Fn as First_Title,
		Template_Title::Fn as Template_Title,
	},
	Test_Source,
};
