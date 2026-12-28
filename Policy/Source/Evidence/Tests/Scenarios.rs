//! # Policy::Evidence::Tests::Scenarios: Scenarios
//!
//! ## Contract
//!
//! - `Scenarios(<Editor>) -> Result<Vec<Scenario>, String>`: scenario rows for
//!   every test file, sorted by file, span start, kind and name and deduped
//!   (the `Scenario::Fn` contract).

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
