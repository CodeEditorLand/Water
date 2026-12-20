//! # Policy::Scenario: VS Code test scenario metadata with source spans
//!
//! ## Contract
//!
//! - `Fn(<Editor>) -> Result<Vec<Scenario>, String>`: parses every `.ts` file
//!   under `<Editor>/src/vs/workbench/api/test` with Rest/OXC and records each
//!   `suite(...)`, `test(...)`, `suite.skip(...)`, `test.skip(...)`,
//!   `suite.only(...)` and `test.only(...)` call whose first argument is a
//!   string literal or an interpolation-free template literal, with exact byte
//!   spans, 1-based line/column, kind (`suite` or `test`) and flags.
//! - `MUST` sort rows by file, span start, kind and name, and dedupe equal
//!   rows.
//! - Refuses an unreadable or unparsable test file (mechanism: `Result` naming
//!   the file).
//!
//! ## Limits
//!
//! - Metadata only: tests are parsed, never executed.
//! - Dynamic titles (identifiers, concatenations, interpolated templates) are
//!   not recorded; only literal titles are kept.
//! - Only the six `suite`/`test` spellings above are recognized.

use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::ast::{Argument, CallExpression, Expression, TemplateLiteral};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::{GetSpan, Span};
use serde::{Deserialize, Serialize};

use crate::Test_Source;

/// One VS Code test scenario row.
#[derive(
	Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(rename_all = "camelCase")]
pub struct Scenario {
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

/// Collects VS Code test scenario metadata from `Editor`.
///
/// # Errors
///
/// Returns an error naming the file when a test file cannot be read or parsed.
pub fn Fn(Editor:&Path) -> Result<Vec<Scenario>, String> {
	let mut Out:Vec<Scenario> = Vec::new();

	for Path in Test_Source::Files(Editor) {
		let Text = std::fs::read_to_string(&Path)
			.map_err(|Error| format!("{}: {Error}", Path.display()))?;

		let mut Collected = Collect_File(&Text, &Path)?;

		let Relative = Test_Source::Relative(Editor, &Path);

		for Row in Collected.drain(..) {
			Out.push(Scenario { File:Relative.clone(), ..Row });
		}
	}

	Out.sort_by(|Left, Right| {
		(&Left.File, Left.Start, &Left.Kind, &Left.Name).cmp(&(
			&Right.File,
			Right.Start,
			&Right.Kind,
			&Right.Name,
		))
	});

	Out.dedup_by(|Left, Right| {
		Left.File == Right.File
			&& Left.Start == Right.Start
			&& Left.Kind == Right.Kind
			&& Left.Name == Right.Name
	});

	Ok(Out)
}

/// Parses one test file and returns scenarios without the relative file path.
fn Collect_File(Text:&str, Path:&Path) -> Result<Vec<Scenario>, String> {
	let Allocator = Allocator::default();

	let Kind = Rest::Classify::SourceType::Fn(&Path.to_string_lossy());

	crate::Parse_Count::Bump();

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

/// AST visitor collecting `suite` and `test` scenario calls.
struct Collector<'a> {
	/// Source text the spans index into.
	Text:&'a str,

	/// Collected rows without file paths.
	Rows:Vec<Scenario>,
}

impl<'a> Collector<'a> {
	/// Records one scenario row for a call span.
	fn Add(&mut self, Kind:&str, Name:&str, Skip:bool, Only:bool, Span:Span) {
		let Start = (Span.start as usize).min(self.Text.len());

		let End = (Span.end as usize).min(self.Text.len());

		let (Line, Column) = Test_Source::Position(self.Text, Start);

		self.Rows.push(Scenario {
			File:String::new(),
			Line,
			Column,
			Start:Span.start,
			End:Span.end,
			Kind:Kind.to_string(),
			Name:Name.to_string(),
			Skip,
			Only,
		});
	}
}

impl<'a> Visit<'a> for Collector<'a> {
	/// Records literal `suite` and `test` calls, including `.skip`/`.only`.
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if let Some((Kind, Skip, Only)) = Callee(&It.callee) {
			if let Some(Name) = First_Title(It) {
				self.Add(&Kind, &Name, Skip, Only, It.span);
			}
		}

		walk::walk_call_expression(self, It);
	}
}

/// Reads the `suite`/`test` callee and its `skip`/`only` modifier.
fn Callee(Callee:&Expression<'_>) -> Option<(String, bool, bool)> {
	match Callee {
		Expression::Identifier(Id) => {
			let Name = Id.name.as_str();

			if Name == "suite" || Name == "test" {
				return Some((Name.to_string(), false, false));
			}

			None
		},

		Expression::StaticMemberExpression(Member) => {
			let Expression::Identifier(Object) = &Member.object else {
				return None;
			};

			let Kind = Object.name.as_str();

			if Kind != "suite" && Kind != "test" {
				return None;
			}

			match Member.property.name.as_str() {
				"skip" => Some((Kind.to_string(), true, false)),

				"only" => Some((Kind.to_string(), false, true)),

				_ => None,
			}
		},

		_ => None,
	}
}

/// Reads the first argument when it is a literal title.
fn First_Title(Call:&CallExpression<'_>) -> Option<String> {
	match Call.arguments.first()? {
		Argument::StringLiteral(Literal) => {
			Literal.value.as_str().map(|Each| Each.to_string())
		},

		Argument::TemplateLiteral(Template) => Template_Title(Template),

		_ => None,
	}
}

/// Reads an interpolation-free template literal title.
fn Template_Title(Template:&TemplateLiteral<'_>) -> Option<String> {
	if !Template.expressions.is_empty() || Template.quasis.len() != 1 {
		return None;
	}

	Template.quasis[0]
		.value
		.cooked
		.as_ref()
		.and_then(|Each| Each.as_str())
		.map(|Each| Each.to_string())
}
