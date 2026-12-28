//! # Policy::Evidence::Tests::Evidence: Evidence
//!
//! ## Contract
//!
//! - `For_File(<Text>, <Path>) -> Result<(Vec<Scenario>, Vec<Evidence>),
//!   String>`: parses one test file once with Rest/OXC and collects both
//!   scenario and corroboration rows without relative file paths.
//! - `Evidence(<Editor>) -> Result<Vec<Evidence>, String>`: corroboration rows
//!   for every test file with per-file interactive/mock filtering, sorted and
//!   deduped (the `Corroborate::Fn` contract).
//! - `Both(<Editor>) -> Result<(Vec<Scenario>, Vec<Evidence>), String>`: both
//!   row sets from one parse per test file, for callers that need both.

pub fn Fn(Editor:&Path) -> Result<Vec<Evidence>, String> {

	let mut Out:BBTreeSet<Evidence> = BBTreeSet::new();

	for Path in Test_Source::Files::Fn(Editor) {
		let Text = Read(&Path)?;

		let (_, Collected) = For_File(&Text, &Path)?;

		Insert_Evidence(
			&Test_Source::Relative::Fn(Editor, &Path),

			Collected,

			&mut Out,
		);
	}

	Ok(Deduped(Out.into_iter().collect()))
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
			For_File::Fn as For_File,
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
