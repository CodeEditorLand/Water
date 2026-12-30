//! # Policy::Evidence::Tests::Support::Deduped: Deduped
//!
//! ## Contract
//!
//! - Leaf `Support::Deduped` of `Policy::Evidence::Tests`; the parent router
//!   contract applies.

pub(in crate::Evidence::Tests) fn Fn(Rows:Vec<Evidence>) -> Vec<Evidence> {

	let mut Out:Vec<Evidence> = Vec::with_capacity(Rows.len());

	for Row in Rows {
		let Duplicate = Out.last().is_some_and(|Last| {
			Last.File == Row.File
				&& Last.Start == Row.Start
				&& Last.Kind == Row.Kind
				&& Last.Name == Row.Name
		});

		if !Duplicate {
			Out.push(Row);
		}
	}

	Out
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
				Insert_Evidence::Fn as Insert_Evidence,
				Read::Fn as Read,
				Sort_Scenarios::Fn as Sort_Scenarios,
			},
		},
	},
	Scenario as Scenario_Module,
	Test_Source,
};
