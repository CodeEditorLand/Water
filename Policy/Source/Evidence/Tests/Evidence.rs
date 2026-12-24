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

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use oxc_allocator::Allocator;
use oxc_ast::ast::Program;
use crate::Test_Source;
use crate::Scenario as Scenario_Module;
use crate::Corroborate;
use crate::Evidence::Scenario::Scenario::Struct as Scenario;
use crate::Evidence::Corroborate::Evidence::Struct as Evidence;
use crate::Evidence::Tests::For_File::Fn as For_File;
use crate::Evidence::Tests::Scenarios::Fn as Scenarios;
use crate::Evidence::Tests::Both::Fn as Both;
use crate::Evidence::Tests::Support::Read::Fn as Read;
use crate::Evidence::Tests::Support::Collect_Both::Fn as Collect_Both;
use crate::Evidence::Tests::Support::Sort_Scenarios::Fn as Sort_Scenarios;
use crate::Evidence::Tests::Support::Insert_Evidence::Fn as Insert_Evidence;
use crate::Evidence::Tests::Support::Deduped::Fn as Deduped;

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
