//! # Policy::Evidence::Tests::Support::Read: Read
//!
//! ## Contract
//!
//! - Leaf `Support::Read` of `Policy::Evidence::Tests`; the parent router
//!   contract applies.

pub(in crate::Evidence::Tests) fn Fn(Path:&Path) -> Result<String, String> {

	std::fs::read_to_string(Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))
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
				Sort_Scenarios::Fn as Sort_Scenarios,
			},
		},
	},
	Scenario as Scenario_Module,
	Test_Source,
};
