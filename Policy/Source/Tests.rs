//! # Policy::Tests: shared single-parse VS Code test-file helpers
//!
//! ## Contract
//!
//! - `For_File(<Text>, <Path>) -> Result<(Vec<Scenario>, Vec<Evidence>),
//!   String>`: parses one test file once with Rest/OXC and collects both
//!   scenario and corroboration rows without relative file paths.
//! - `Scenarios(<Editor>) -> Result<Vec<Scenario>, String>`: scenario rows for
//!   every test file, sorted by file, span start, kind and name and deduped
//!   (the `Scenario::Fn` contract).
//! - `Evidence(<Editor>) -> Result<Vec<Evidence>, String>`: corroboration rows
//!   for every test file with per-file interactive/mock filtering, sorted and
//!   deduped (the `Corroborate::Fn` contract).
//! - `Both(<Editor>) -> Result<(Vec<Scenario>, Vec<Evidence>), String>`: both
//!   row sets from one parse per test file, for callers that need both.
//! - Refuses an unreadable or unparsable test file (mechanism: `Result` naming
//!   the file).
//!
//! ## Limits
//!
//! - Discovery and relative paths come from `Test_Source`; files outside
//!   `src/vs/workbench/api/test` are not scanned.
//! - `For_File` always runs both collectors; `Scenarios` and `Evidence` discard
//!   the other row set rather than re-parsing.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use oxc_allocator::Allocator;

use oxc_ast::ast::Program;

use oxc_parser::Parser;

use crate::{
	Corroborate::{self, Evidence},
	Scenario::{self as Scenario_Module, Scenario},
	Test_Source,
};

/// Parses one test file once and returns scenario and evidence rows without
/// relative file paths.
///
/// # Errors
///
/// Returns an `Err` naming the path and parser diagnostics when the source
/// does not parse.
pub fn For_File(
	Text:&str,

	Path:&Path,
) -> Result<(Vec<Scenario>, Vec<Evidence>), String> {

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

	Ok(Collect_Both(Text, &Parsed.program))
}

/// Collects scenario rows for every test file under `Editor`.
///
/// # Errors
///
/// Returns an error naming the file when a test file cannot be read or parsed.
pub fn Scenarios(Editor:&Path) -> Result<Vec<Scenario>, String> {

	let mut Out:Vec<Scenario> = Vec::new();

	for Path in Test_Source::Files(Editor) {
		let Text = Read(&Path)?;

		let (Collected, _) = For_File(&Text, &Path)?;

		let Relative = Test_Source::Relative(Editor, &Path);

		for Row in Collected {
			Out.push(Scenario { File:Relative.clone(), ..Row });
		}
	}

	Sort_Scenarios(&mut Out);

	Ok(Out)
}

/// Collects corroboration rows for every test file under `Editor`.
///
/// # Errors
///
/// Returns an error naming the file when a test file cannot be read or parsed.
pub fn Evidence(Editor:&Path) -> Result<Vec<Evidence>, String> {

	let mut Out:BBTreeSet<Evidence> = BBTreeSet::new();

	for Path in Test_Source::Files(Editor) {
		let Text = Read(&Path)?;

		let (_, Collected) = For_File(&Text, &Path)?;

		let Relative = Test_Source::Relative(Editor, &Path);

		Insert_Evidence(&Relative, Collected, &mut Out);
	}

	Ok(Deduped(Out.into_iter().collect()))
}

/// Collects scenario and corroboration rows from one parse per test file.
///
/// # Errors
///
/// Returns an error naming the file when a test file cannot be read or parsed.
pub fn Both(Editor:&Path) -> Result<(Vec<Scenario>, Vec<Evidence>), String> {

	let mut Scenarios_Out:Vec<Scenario> = Vec::new();

	let mut Evidence_Out:BBTreeSet<Evidence> = BBTreeSet::new();

	for Path in Test_Source::Files(Editor) {
		let Text = Read(&Path)?;

		let (Collected_Scenarios, Collected_Evidence) = For_File(&Text, &Path)?;

		let Relative = Test_Source::Relative(Editor, &Path);

		for Row in Collected_Scenarios {
			Scenarios_Out.push(Scenario { File:Relative.clone(), ..Row });
		}

		Insert_Evidence(&Relative, Collected_Evidence, &mut Evidence_Out);
	}

	Sort_Scenarios(&mut Scenarios_Out);

	Ok((Scenarios_Out, Deduped(Evidence_Out.into_iter().collect())))
}

/// Reads one test file, naming the path on failure.
fn Read(Path:&Path) -> Result<String, String> {

	std::fs::read_to_string(Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))
}

/// Runs both collectors over one parsed program.
fn Collect_Both<'a>(
	Text:&'a str,

	Program:&Program<'a>,
) -> (Vec<Scenario>, Vec<Evidence>) {

	let Scenarios = Scenario_Module::Collect_Program(Text, Program);

	let Evidence = Corroborate::Collect_Program(Text, Program);

	(Scenarios, Evidence)
}

/// Sorts scenario rows by file, span start, kind and name and drops equal
/// rows.
fn Sort_Scenarios(Rows:&mut Vec<Scenario>) {

	Rows.sort_by(|Left, Right| {
		(&Left.File, Left.Start, &Left.Kind, &Left.Name).cmp(&(
			&Right.File,

			Right.Start,

			&Right.Kind,

			&Right.Name,
		))
	});

	Rows.dedup_by(|Left, Right| {
		Left.File == Right.File
			&& Left.Start == Right.Start
			&& Left.Kind == Right.Kind
			&& Left.Name == Right.Name
	});
}

/// Keeps `Mock` evidence only in files that also contain an interactive
/// reference, then inserts rows keyed by file and span facts.
fn Insert_Evidence(
	Relative:&str,

	Collected:Vec<Evidence>,

	Out:&mut BBTreeSet<Evidence>,
) {

	let Has_Interactive = Collected.iter().any(|Row| Row.Kind == "Interactive");

	for Row in Collected {
		if !Has_Interactive && Row.Kind == "Mock" {
			continue;
		}

		Out.insert(Evidence { File:Relative.to_string(), ..Row });
	}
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
