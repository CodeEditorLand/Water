//! # Policy::Evidence::Tests::For_File: For_File
//!
//! ## Contract
//!
//! - `For_File(<Text>, <Path>) -> Result<(Vec<Scenario>, Vec<Evidence>),
//!   String>`: parses one test file once with Rest/OXC and collects both
//!   scenario and corroboration rows without relative file paths.

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use oxc_allocator::Allocator;
use oxc_ast::ast::Program;
use crate::Test_Source;
use crate::Scenario as Scenario_Module;
use crate::Corroborate;
use crate::Evidence::Scenario::Scenario::Struct as Scenario;
use crate::Evidence::Corroborate::Evidence::Struct as Evidence;
use crate::Evidence::Tests::Scenarios::Fn as Scenarios;
use crate::Evidence::Tests::Both::Fn as Both;
use crate::Evidence::Tests::Support::Read::Fn as Read;
use crate::Evidence::Tests::Support::Collect_Both::Fn as Collect_Both;
use crate::Evidence::Tests::Support::Sort_Scenarios::Fn as Sort_Scenarios;
use crate::Evidence::Tests::Support::Insert_Evidence::Fn as Insert_Evidence;
use crate::Evidence::Tests::Support::Deduped::Fn as Deduped;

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
