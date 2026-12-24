//! # Policy::Evidence::Corroborate::Interactive: Interactive
//!
//! ## Contract
//!
//! - `MUST` keep `Interactive` and `Skip` evidence for every file, and keep
//!   `Mock` evidence only in files that also contain an interactive reference.

use std::path::Path;
use oxc_ast::ast::{
	CallExpression,
	Expression,
	IdentifierReference,
	Program,
	StaticMemberExpression,
	TSTypeName,
	TSTypeReference,
};
use oxc_ast_visit::{Visit, walk};
use oxc_span::{GetSpan, Span};
use serde::{Deserialize, Serialize};
use crate::Test_Source;
use crate::Evidence::Corroborate::Evidence::Struct as Evidence;
use crate::Evidence::Corroborate::Collect_Program::Fn as Collect_Program;
use crate::Evidence::Corroborate::Collector::Struct as Collector;
use crate::Evidence::Corroborate::Callee_Name::Fn as Callee_Name;

/// Interactive VS Code API names corroborated from tests.
pub(in crate::Evidence::Corroborate) const Const:[&str; 10] = [
	"showInformationMessage",
	"showWarningMessage",
	"showErrorMessage",
	"showQuickPick",
	"showInputBox",
	"createQuickPick",
	"createInputBox",
	"showWorkspaceFolderPick",
	"showOpenDialog",
	"showSaveDialog",
];
