//! # Policy::Evidence::Tests::Support::Insert_Evidence: Insert_Evidence
//!
//! ## Contract
//!
//! - Leaf `Support::Insert_Evidence` of `Policy::Evidence::Tests`; the parent router contract applies.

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
use crate::Evidence::Tests::Support::Deduped::Fn as Deduped;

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
