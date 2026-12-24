//! # Policy::Evidence::Tests::Scenarios: Scenarios
//!
//! ## Contract
//!
//! - `Scenarios(<Editor>) -> Result<Vec<Scenario>, String>`: scenario rows for
//!   every test file, sorted by file, span start, kind and name and deduped
//!   (the `Scenario::Fn` contract).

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
use crate::Evidence::Tests::Both::Fn as Both;
use crate::Evidence::Tests::Support::Read::Fn as Read;
use crate::Evidence::Tests::Support::Collect_Both::Fn as Collect_Both;
use crate::Evidence::Tests::Support::Sort_Scenarios::Fn as Sort_Scenarios;
use crate::Evidence::Tests::Support::Insert_Evidence::Fn as Insert_Evidence;
use crate::Evidence::Tests::Support::Deduped::Fn as Deduped;

pub fn Fn(Editor:&Path) -> Result<Vec<Scenario>, String> {
	let mut Out:Vec<Scenario> = Vec::new();

	for Path in Test_Source::Files::Fn(Editor) {
		let Text = Read(&Path)?;

		let (Collected, _) = For_File(&Text, &Path)?;

		let Relative = Test_Source::Relative::Fn(Editor, &Path);

		for Row in Collected {
			Out.push(Scenario { File:Relative.clone(), ..Row });
		}
	}

	Sort_Scenarios(&mut Out);

	Ok(Out)
}
