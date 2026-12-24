//! # Policy::Evidence::Tests::Support::Sort_Scenarios: Sort_Scenarios
//!
//! ## Contract
//!
//! - Leaf `Support::Sort_Scenarios` of `Policy::Evidence::Tests`; the parent router contract applies.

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
use crate::Evidence::Tests::Support::Insert_Evidence::Fn as Insert_Evidence;
use crate::Evidence::Tests::Support::Deduped::Fn as Deduped;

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
