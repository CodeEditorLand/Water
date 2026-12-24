//! # Policy::Evidence::Tests::Support::Deduped: Deduped
//!
//! ## Contract
//!
//! - Leaf `Support::Deduped` of `Policy::Evidence::Tests`; the parent router contract applies.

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
use crate::Evidence::Tests::Support::Insert_Evidence::Fn as Insert_Evidence;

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
