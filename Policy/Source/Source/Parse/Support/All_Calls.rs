//! # Policy::Source::Parse::Support::All_Calls: All_Calls
//!
//! ## Contract
//!
//! - Leaf `Support::All_Calls` of `Policy::Source::Parse`; the parent router contract applies.

pub(in crate::Source::Parse) fn Fn(Module:&Parsed_Module) -> Vec<&crate::Parse::Module::Data::Call::Struct> {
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
use Schema::Schema::Protocol;
use Schema::Schema::Protocol::Struct as Protocol_Struct;
use crate::Digest;
use crate::Graph;
use crate::Source::Parse::Module;
use crate::Contract::Model::Structure::Graph::Struct as Graph_Model;
use crate::Contract::Model::Structure::Input_Digest::Struct as Input_Digest;
use crate::Parse::Module::Data::Command_Registration::Struct as Command_Registration;
use crate::Parse::Module::Data::Module::Struct as Parsed_Module;
use crate::Source::Parse::Support::Parser_Version::Const as Parser_Version;
use crate::Source::Parse::Parsed::Struct as Parsed;
use crate::Source::Parse::Parse_Editor::Fn as Parse_Editor;
use crate::Source::Parse::Support::Relative::Fn as Relative;
use crate::Source::Parse::Support::Editor_Commit::Fn as Editor_Commit;
use crate::Source::Parse::Support::Discover_Command_Files::Fn as Discover_Command_Files;
use crate::Source::Parse::Entry::Graph::Fn as Graph_Fn;
use crate::Source::Parse::Entry::Editor::Fn as Editor_Fn;
