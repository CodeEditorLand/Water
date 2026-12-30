//! # Policy::Source::Parse::Support::Discover_Command_Files: Discover_Command_Files
//!
//! ## Contract
//!
//! - Leaf `Support::Discover_Command_Files` of `Policy::Source::Parse`; the
//!   parent router contract applies.

pub(in crate::Source::Parse) fn Fn(
	Editor:&Path,

	Needed:&BBTreeSet<String>,
) -> Result<Vec<PathBuf>, String> {

	if Needed.is_empty() {
		return Ok(Vec::new());
	}

	let Workbench = Editor.join("src/vs/workbench");

	if !Workbench.is_dir() {
		return Ok(Vec::new());
	}

	let Candidates = Hosted::Walk::FilesAnySkipping::Fn(
		&Workbench,

		&["ts"],

		&["test", "node_modules", "target"],
	);

	let mut Out = Vec::new();

	for Path in Candidates {
		let Ok(Text) = std::fs::read_to_string(&Path) else {
			continue;
		};

		if !Text.contains("registerCommand") {
			continue;
		}

		if Needed.iter().any(|ID| Text.contains(ID)) {
			Out.push(Path);
		}
	}

	Ok(Out)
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
			Editor_Commit::Fn as Editor_Commit,
			Parser_Version::Const as Parser_Version,
			Relative::Fn as Relative,
		},
	},
};
