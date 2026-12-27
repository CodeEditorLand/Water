//! # Policy::Evidence::Corroborate::Interactive: Interactive
//!
//! ## Contract
//!
//! - `MUST` keep `Interactive` and `Skip` evidence for every file, and keep
//!   `Mock` evidence only in files that also contain an interactive reference.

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

use std::path::Path;

use Syntactic::TypeScript::Oxc::Ast::ast::{
	CallExpression,
	Expression,
	IdentifierReference,
	Program,
	StaticMemberExpression,
	TSTypeName,
	TSTypeReference,
};
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::{GetSpan, Span};
use serde::{Deserialize, Serialize};

use crate::{
	Evidence::Corroborate::{
		Callee_Name::Fn as Callee_Name,
		Collect_Program::Fn as Collect_Program,
		Collector::Struct as Collector,
		Evidence::Struct as Evidence,
	},
	Test_Source,
};
