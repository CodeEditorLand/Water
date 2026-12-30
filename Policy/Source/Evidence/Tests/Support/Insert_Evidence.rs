//! # Policy::Evidence::Tests::Support::Insert_Evidence: Insert_Evidence
//!
//! ## Contract
//!
//! - Leaf `Support::Insert_Evidence` of `Policy::Evidence::Tests`; the parent
//!   router contract applies.

pub(in crate::Evidence::Tests) fn Fn(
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
				Read::Fn as Read,
				Sort_Scenarios::Fn as Sort_Scenarios,
			},
		},
	},
	Scenario as Scenario_Module,
	Test_Source,
};
