//! # Policy::Evidence::Tests::For_File: For_File
//!
//! ## Contract
//!
//! - `For_File(<Text>, <Path>) -> Result<(Vec<Scenario>, Vec<Evidence>),
//!   String>`: parses one test file once with Rest/OXC and collects both
//!   scenario and corroboration rows without relative file paths.

pub fn Fn(
	Text:&str,

	Path:&Path,
) -> Result<(Vec<Scenario>, Vec<Evidence>), String> {

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,

		Text,

		&Path.to_string_lossy(),
	);

	if !Parsed.diagnostics.is_empty() {
		let Errors:Vec<String> =
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed);

		return Err(format!(
			"{}: parse errors: {}",

			Path.display(),

			Errors.join("; ")
		));
	}

	Ok(Collect_Both(Text, &Parsed.program))
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use Syntactic::TypeScript::Oxc::{Allocator, Ast::ast::Program};

use crate::{
	Corroborate,
	Evidence::{
		Corroborate::Evidence::Struct as Evidence,
		Scenario::Scenario::Struct as Scenario,
		Tests::{
			Both::Fn as Both,
			Scenarios::Fn as Scenarios,
			Support::{
				Collect_Both::Fn as Collect_Both,
				Deduped::Fn as Deduped,
				Insert_Evidence::Fn as Insert_Evidence,
				Read::Fn as Read,
				Sort_Scenarios::Fn as Sort_Scenarios,
			},
		},
	},
	Scenario as Scenario_Module,
	Test_Source,
};
