//! # Policy::Evidence::Tests::Support::Collect_Both: Collect_Both
//!
//! ## Contract
//!
//! - Leaf `Support::Collect_Both` of `Policy::Evidence::Tests`; the parent
//!   router contract applies.

pub(in crate::Evidence::Tests) fn Fn<'a>(
	Text:&'a str,

	Program:&Program<'a>,
) -> (Vec<Scenario>, Vec<Evidence>) {

	let Scenarios = Scenario_Module::Collect_Program::Fn(Text, Program);

	(Scenarios, Corroborate::Collect_Program::Fn(Text, Program))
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
