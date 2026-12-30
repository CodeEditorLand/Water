//! # Policy::Source::Parse::Parsed: Parsed
//!
//! ## Contract
//!
//! - `Parse_Editor(<Editor>) -> Result<Parsed, String>`: discovers every
//!   `extHost*.ts` module under `Editor/src/vs/workbench/api/common`, parses
//!   it, discovers command registration files for literal
//!   `executeCommand('<id>')` targets, and hashes every pinned source file.

pub struct Struct {

	/// Parsed modules keyed by path relative to the Editor root.
	pub Modules:BBTreeMap<String, Parsed_Module>,

	/// Parsed protocol channels and aliases.
	pub Protocol:Protocol::Struct,

	/// Command registrations found in workbench modules.
	pub Commands:Vec<Command_Registration>,

	/// Pinned source inputs with their digests, sorted.
	pub Inputs:Vec<Input_Digest>,

	/// Digest over all pinned inputs.
	pub Source_Digest:String,

	/// Editor git commit when available.
	pub Editor_Commit:Option<String>,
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
		Support::{
			All_Calls::Fn as All_Calls,
			Discover_Command_Files::Fn as Discover_Command_Files,
			Editor_Commit::Fn as Editor_Commit,
			Parser_Version::Const as Parser_Version,
			Relative::Fn as Relative,
		},
	},
};

use self::Struct as Parsed;
