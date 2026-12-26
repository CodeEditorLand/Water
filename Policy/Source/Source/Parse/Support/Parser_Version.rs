//! # Policy::Source::Parse::Support::Parser_Version: Parser_Version
//!
//! ## Contract
//!
//! - Leaf `Support::Parser_Version` of `Policy::Source::Parse`; the parent
//!   router contract applies.

pub const Const:&str = "Policy/0.0.1/oxc-0.163";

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
			Relative::Fn as Relative,
		},
	},
};
