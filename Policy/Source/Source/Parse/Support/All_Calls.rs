//! # Policy::Source::Parse::Support::All_Calls: All_Calls
//!
//! ## Contract
//!
//! - Leaf `Support::All_Calls` of `Policy::Source::Parse`; the parent router
//!   contract applies.

pub(in crate::Source::Parse) fn Fn(
	Module:&Parsed_Module,
) -> Vec<&crate::Parse::Module::Data::Call::Struct> {

	let mut Out = Vec::new();

	for Function in Module.Functions.values() {
		Out.extend(Function.Calls.iter());
	}

	for Class in Module.Classes.values() {
		for Function in Class.Methods.values() {
			Out.extend(Function.Calls.iter());
		}
	}

	for Methods in Module.Namespaces.values() {
		for Function in Methods.values() {
			Out.extend(Function.Calls.iter());
		}
	}

	Out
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
			Discover_Command_Files::Fn as Discover_Command_Files,
			Editor_Commit::Fn as Editor_Commit,
			Parser_Version::Const as Parser_Version,
			Relative::Fn as Relative,
		},
	},
};
