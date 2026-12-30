//! # Policy::Source::Parse::Entry::Fn: Fn
//!
//! ## Contract
//!
//! - Leaf `Entry::Fn` of `Policy::Source::Parse`; the parent router contract
//!   applies.

pub fn Fn(Editor:&Path) -> Result<Graph_Model, String> {

	let Parsed = Parse_Editor(Editor)?;

	Graph::Build::Fn(Graph::Input::Struct {
		Modules:Parsed.Modules,

		Protocol:Parsed.Protocol,

		Commands:Parsed.Commands,

		Inputs:Parsed.Inputs,

		Source_Digest:Parsed.Source_Digest,

		Parser:Parser_Version.to_string(),

		Editor_Commit:Parsed.Editor_Commit,
	})
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use Schema::Schema::{Protocol, Protocol::Struct as Protocol_Struct};

use crate::{
	Contract::Model::Structure::{
		Graph::Struct as Graph_Model,
		Input_Digest::Struct as Input_Digest,
	},
	Digest,
	Graph,
	Parse::Module::Data::{
		Command_Registration::Struct as Command_Registration,
		Module::Struct as Parsed_Module,
	},
	Source::Parse::{
		Entry::{Editor::Fn as Editor_Fn, Graph::Fn as Graph_Fn},
		Module,
		Parse_Editor::Fn as Parse_Editor,
		Parsed::Struct as Parsed,
		Support::{
			All_Calls::Fn as All_Calls,
			Discover_Command_Files::Fn as Discover_Command_Files,
			Editor_Commit::Fn as Editor_Commit,
			Parser_Version::Const as Parser_Version,
			Relative::Fn as Relative,
		},
	},
};
