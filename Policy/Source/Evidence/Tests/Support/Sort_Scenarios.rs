//! # Policy::Evidence::Tests::Support::Sort_Scenarios: Sort_Scenarios
//!
//! ## Contract
//!
//! - Leaf `Support::Sort_Scenarios` of `Policy::Evidence::Tests`; the parent
//!   router contract applies.

pub(in crate::Evidence::Tests) fn Fn(Rows:&mut Vec<Scenario>) {

	Rows.sort_by(|Left, Right| {
		(&Left.File, Left.Start, &Left.Kind, &Left.Name).cmp(&(
			&Right.File,

			Right.Start,

			&Right.Kind,

			&Right.Name,
		))
	});

	Rows.dedup_by(|Left, Right| {
		Left.File == Right.File
			&& Left.Start == Right.Start
			&& Left.Kind == Right.Kind
			&& Left.Name == Right.Name
	});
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
			},
		},
	},
	Scenario as Scenario_Module,
	Test_Source,
};
