//! # Policy::Evidence::Corroborate::Evidence: Evidence
//!
//! ## Contract
//!
//! - `Fn(<Editor>) -> Result<Vec<Evidence>, String>`: parses every `.ts` file
//!   under `<Editor>/src/vs/workbench/api/test` with Rest/OXC (once per file,
//!   shared with `Scenario` via `Tests::For_File`) and records interactive API
//!   references, `.skip()` calls and `mock`/`stub` uses with exact byte spans,
//!   1-based line/column and collapsed source text.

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

	/// `Interactive`, `Skip` or `Mock`.
	pub Kind:String,

	/// Exact API or marker name.
	pub Name:String,

	/// Collapsed source text of the span.
	pub Text:String,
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
		Callee_Name::Fn as Callee_Name,
		Collect_Program::Fn as Collect_Program,
		Collector::Struct as Collector,
		Interactive::Const as Interactive,
	},
	Test_Source,
};
