//! # Policy::Evidence::Tests::Support::Read: Read
//!
//! ## Contract
//!
//! - Leaf `Support::Read` of `Policy::Evidence::Tests`; the parent router contract applies.

pub(in crate::Evidence::Tests) fn Fn(Path:&Path) -> Result<String, String> {
	std::fs::read_to_string(Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))
}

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
use crate::Evidence::Tests::Support::Collect_Both::Fn as Collect_Both;
use crate::Evidence::Tests::Support::Sort_Scenarios::Fn as Sort_Scenarios;
use crate::Evidence::Tests::Support::Insert_Evidence::Fn as Insert_Evidence;
use crate::Evidence::Tests::Support::Deduped::Fn as Deduped;
