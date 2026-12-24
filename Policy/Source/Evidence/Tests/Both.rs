//! # Policy::Evidence::Tests::Both: Both
//!
//! ## Contract
//!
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
use crate::Evidence::Tests::Support::Read::Fn as Read;
use crate::Evidence::Tests::Support::Collect_Both::Fn as Collect_Both;
use crate::Evidence::Tests::Support::Sort_Scenarios::Fn as Sort_Scenarios;
use crate::Evidence::Tests::Support::Insert_Evidence::Fn as Insert_Evidence;
use crate::Evidence::Tests::Support::Deduped::Fn as Deduped;

pub fn Fn(Editor:&Path) -> Result<(Vec<Scenario>, Vec<Evidence>), String> {
	let mut Scenarios_Out:Vec<Scenario> = Vec::new();

	let mut Evidence_Out:BBTreeSet<Evidence> = BBTreeSet::new();

	for Path in Test_Source::Files::Fn(Editor) {
		let Text = Read(&Path)?;

		let (Collected_Scenarios, Collected_Evidence) = For_File(&Text, &Path)?;

		let Relative = Test_Source::Relative::Fn(Editor, &Path);

		for Row in Collected_Scenarios {
			Scenarios_Out.push(Scenario { File:Relative.clone(), ..Row });
		}

		Insert_Evidence(&Relative, Collected_Evidence, &mut Evidence_Out);
	}

	Sort_Scenarios(&mut Scenarios_Out);

	Ok((Scenarios_Out, Deduped(Evidence_Out.into_iter().collect())))
}
