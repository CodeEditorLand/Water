//! # Policy::Corroborate: VS Code test corroboration with source spans
//!
//! ## Contract
//!
//! - `Fn(<Editor>) -> Result<Vec<Evidence>, String>`: parses every `.ts` file
//!   under `<Editor>/src/vs/workbench/api/test` with Rest/OXC (once per file,
//!   shared with `Scenario` via `Tests::For_File`) and records interactive API
//!   references, `.skip()` calls and `mock`/`stub` uses with exact byte spans,
//!   1-based line/column and collapsed source text.
//! - `MUST` keep `Interactive` and `Skip` evidence for every file, and keep
//!   `Mock` evidence only in files that also contain an interactive reference.
//! - `MUST` sort evidence by file, span start, kind and name, and dedupe equal
//!   rows.
//! - Refuses an unreadable or unparsable test file (mechanism: `Result` naming
//!   the file).
//!
//! ## Limits
//!
//! - Secondary corroboration only: never changes static effect/strategy rows.
//! - Only the listed interactive API names and the `skip`/`mock`/`stub`
//!   spellings are recognized.
//! - Files outside `src/vs/workbench/api/test` are not scanned.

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

/// Interactive VS Code API names corroborated from tests.
const Interactive:[&str; 10] = [
	"showInformationMessage",

	"showWarningMessage",

	"showErrorMessage",

	"showQuickPick",

	"showInputBox",

	"createQuickPick",

	"createInputBox",

	"showWorkspaceFolderPick",

	"showOpenDialog",

	"showSaveDialog",
];

/// One test corroboration row written to `Policy.json`.
#[derive(
	Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(rename_all = "camelCase")]
pub struct Evidence {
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

/// Collects test corroboration evidence from `Editor`.
///
/// # Errors
///
/// Returns an error naming the file when a test file cannot be read or parsed.
pub fn Fn(Editor:&Path) -> Result<Vec<Evidence>, String> {
	crate::Tests::Evidence(Editor)
}

/// Collects evidence rows from an already parsed program without file paths.
pub(crate) fn Collect_Program<'a>(
	Text:&'a str,
	Program:&Program<'a>,
) -> Vec<Evidence> {
	let mut Collector = Collector { Text, Rows:Vec::new() };

	Collector.visit_program(Program);

	Collector.Rows
}

/// AST visitor collecting interactive, skip and mock evidence.
struct Collector<'a> {
	/// Source text the spans index into.
	Text:&'a str,

	/// Collected rows without file paths.
	Rows:Vec<Evidence>,
}

impl<'a> Collector<'a> {
	/// Adds one evidence row for a span.
	fn Add(&mut self, Kind:&str, Name:&str, Span:Span) {
		let Start = (Span.start as usize).min(self.Text.len());

		let End = (Span.end as usize).min(self.Text.len());

		let Text = Test_Source::Collapsed(self.Text, Start, End);

		let (Line, Column) = Test_Source::Position(self.Text, Start);

		self.Rows.push(Evidence {
			File:String::new(),
			Line,
			Column,
			Start:Span.start,
			End:Span.end,
			Kind:Kind.to_string(),
			Name:Name.to_string(),
			Text,
		});
	}
}

impl<'a> Visit<'a> for Collector<'a> {
	/// Records `.skip()` calls, `mock`/`stub` calls and interactive callees.
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if let Some(Name) = Callee_Name(&It.callee) {
			if Name == "skip" {
				self.Add("Skip", "skip", It.span);
			} else if Name == "mock" || Name == "stub" {
				self.Add("Mock", &Name, It.span);
			} else if Interactive.contains(&Name.as_str()) {
				self.Add("Interactive", &Name, It.span);
			}
		}

		walk::walk_call_expression(self, It);
	}

	/// Records `mock` identifier references (e.g. generic `mock<Shape>`).
	fn visit_identifier_reference(&mut self, It:&IdentifierReference<'a>) {
		if It.name.as_str() == "mock" {
			self.Add("Mock", "mock", It.span);
		}

		walk::walk_identifier_reference(self, It);
	}

	/// Records interactive API member references outside calls.
	fn visit_static_member_expression(
		&mut self,

		It:&StaticMemberExpression<'a>,
	) {
		let Name = It.property.name.as_str();

		if Interactive.contains(&Name) {
			self.Add("Interactive", Name, It.span);
		}

		walk::walk_static_member_expression(self, It);
	}

	/// Records `mock<MainThread*Shape>` type references as mock evidence.
	fn visit_ts_type_reference(&mut self, It:&TSTypeReference<'a>) {
		if let TSTypeName::IdentifierReference(Name) = &It.type_name {
			let Text = Name.name.as_str();

			if Text.starts_with("MainThread") && Text.ends_with("Shape") {
				self.Add("Mock", Text, It.span);
			}
		}

		walk::walk_ts_type_reference(self, It);
	}
}

/// Reads the final callee name from an identifier or member expression.
fn Callee_Name(Callee:&Expression<'_>) -> Option<String> {
	match Callee {
		Expression::Identifier(Id) => Some(Id.name.to_string()),

		Expression::StaticMemberExpression(Member) => {
			Some(Member.property.name.to_string())
		},

		_ => None,
	}
}
