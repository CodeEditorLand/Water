//! # Policy::Corroborate: VS Code test corroboration with source spans
//!
//! ## Contract
//!
//! - `Fn(<Editor>) -> Result<Vec<Evidence>, String>`: parses every `.ts` file
//!   under `<Editor>/src/vs/workbench/api/test` with Rest/OXC and records
//!   interactive API references, `.skip()` calls and `mock`/`stub` uses with
//!   exact byte spans, 1-based line/column and collapsed source text.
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

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use oxc_allocator::Allocator;
use oxc_ast::ast::{
	CallExpression,
	Expression,
	IdentifierReference,
	StaticMemberExpression,
	TSTypeName,
	TSTypeReference,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::{GetSpan, Span};
use serde::{Deserialize, Serialize};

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
	let Root = Editor
		.join("src")
		.join("vs")
		.join("workbench")
		.join("api")
		.join("test");

	if !Root.is_dir() {
		return Ok(Vec::new());
	}

	let Files = Hosted::Walk::Files_Any_Skipping(&Root, &["ts"], &[]);

	let mut Out:BBTreeSet<Evidence> = BBTreeSet::new();

	for Path in Files {
		let Text = std::fs::read_to_string(&Path)
			.map_err(|Error| format!("{}: {Error}", Path.display()))?;

		let Relative = Relative(Editor, &Path);

		let mut Collected = Collect_File(&Text, &Path)?;

		let Has_Interactive =
			Collected.iter().any(|Row| Row.Kind == "Interactive");

		if !Has_Interactive {
			Collected.retain(|Row| Row.Kind != "Mock");
		}

		for Row in Collected {
			Out.insert(Evidence { File:Relative.clone(), ..Row });
		}
	}

	Ok(Deduped(Out.into_iter().collect()))
}

/// Removes rows sharing file, span start, kind and name, keeping the first in
/// sorted order.
fn Deduped(Rows:Vec<Evidence>) -> Vec<Evidence> {
	let mut Out:Vec<Evidence> = Vec::with_capacity(Rows.len());

	for Row in Rows {
		let Duplicate = Out.last().is_some_and(|Last| {
			Last.File == Row.File
				&& Last.Start == Row.Start
				&& Last.Kind == Row.Kind
				&& Last.Name == Row.Name
		});

		if !Duplicate {
			Out.push(Row);
		}
	}

	Out
}

/// Parses one test file and returns evidence without the relative file path.
fn Collect_File(Text:&str, Path:&Path) -> Result<Vec<Evidence>, String> {
	let Allocator = Allocator::default();

	let Kind = Rest::Classify::SourceType::Fn(&Path.to_string_lossy());

	let Parsed = Parser::new(&Allocator, Text, Kind).parse();

	if !Parsed.diagnostics.is_empty() {
		let Errors:Vec<String> =
			Parsed.diagnostics.iter().map(|Each| Each.to_string()).collect();

		return Err(format!(
			"{}: parse errors: {}",
			Path.display(),
			Errors.join("; ")
		));
	}

	let mut Collector = Collector { Text, Rows:Vec::new() };

	Collector.visit_program(&Parsed.program);

	Ok(Collector.Rows)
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

		let Text = self
			.Text
			.get(Start..End)
			.unwrap_or("")
			.split_whitespace()
			.collect::<Vec<_>>()
			.join(" ");

		let (Line, Column) = Position(self.Text, Start);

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

/// Computes 1-based line and column for a byte offset.
fn Position(Text:&str, Offset:usize) -> (usize, usize) {
	let Prefix = Text.get(..Offset).unwrap_or("");

	let Line = Prefix.matches('\n').count() + 1;

	let Column = Prefix
		.rsplit('\n')
		.next()
		.map(|Each| Each.chars().count() + 1)
		.unwrap_or(1);

	(Line, Column)
}

/// Path relative to the Editor root with forward slashes.
fn Relative(Editor:&Path, Path:&Path) -> String {
	Path.strip_prefix(Editor)
		.unwrap_or(Path)
		.components()
		.map(|Component| Component.as_os_str().to_string_lossy().to_string())
		.collect::<Vec<_>>()
		.join("/")
}
